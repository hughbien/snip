use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::process::{Command, Stdio};

use snip_core::config::Preview;
use snip_core::name::Snippet;

pub fn pick(
    root: &Path,
    snippets: &[Snippet],
    preview: &Preview,
) -> Result<Option<String>, String> {
    if !io::stdin().is_terminal() {
        return Err("cannot open picker without a terminal".to_owned());
    }

    let mut command = Command::new("fzf");
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    for argument in preview_arguments(preview) {
        command.arg(argument);
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("cannot run fzf: {error}"))?;

    let write_result = match child.stdin.take() {
        Some(mut stdin) => {
            let input = picker_input(root, snippets, preview.command.is_some());
            let result = stdin.write_all(input.as_bytes());
            drop(stdin);
            result
        }
        None => Ok(()),
    };

    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot wait for fzf: {error}"))?;

    if let Err(error) = write_result
        && error.kind() != io::ErrorKind::BrokenPipe
    {
        return Err(format!("cannot write to fzf: {error}"));
    }

    if !output.status.success() {
        if matches!(output.status.code(), Some(1) | Some(130)) {
            return Ok(None);
        }
        return Err(format!(
            "fzf failed with {}",
            describe_status(&output.status)
        ));
    }

    let stdout =
        String::from_utf8(output.stdout).map_err(|_| "fzf returned invalid UTF-8".to_owned())?;
    Ok(selected_name(&stdout))
}

fn picker_input(root: &Path, snippets: &[Snippet], with_paths: bool) -> String {
    let mut input = String::new();
    for snippet in snippets {
        input.push_str(&snippet.name);
        if with_paths {
            input.push('\t');
            input.push_str(&root.join(&snippet.path).to_string_lossy());
        }
        input.push('\n');
    }
    input
}

fn selected_name(output: &str) -> Option<String> {
    let selected = output.trim_end_matches(['\r', '\n']);
    let name = selected.split_once('\t').map_or(selected, |(name, _)| name);
    (!name.is_empty()).then(|| name.to_owned())
}

fn preview_arguments(preview: &Preview) -> Vec<String> {
    let Some(command) = &preview.command else {
        return Vec::new();
    };
    let command = command.replace("{}", "{2}");
    let mut arguments = vec![
        "--delimiter=\t".to_owned(),
        "--with-nth=1".to_owned(),
        "--nth=1".to_owned(),
        format!("--preview={command}"),
    ];
    if let Some(size) = &preview.size {
        arguments.push(format!("--preview-window={size}"));
    }
    arguments
}

fn describe_status(status: &std::process::ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit status {code}"),
        None => "a signal".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn omits_preview_options_when_unset() {
        assert!(preview_arguments(&Preview::default()).is_empty());
        assert!(
            preview_arguments(&Preview {
                command: None,
                size: Some("right:50%".to_owned()),
            })
            .is_empty()
        );
    }

    #[test]
    fn builds_preview_command_and_size() {
        assert_eq!(
            preview_arguments(&Preview {
                command: Some("bat --style=numbers {}".to_owned()),
                size: Some("right:50%".to_owned()),
            }),
            vec![
                "--delimiter=\t".to_owned(),
                "--with-nth=1".to_owned(),
                "--nth=1".to_owned(),
                "--preview=bat --style=numbers {2}".to_owned(),
                "--preview-window=right:50%".to_owned(),
            ]
        );
    }

    #[test]
    fn omits_preview_window_when_size_is_unset() {
        assert_eq!(
            preview_arguments(&Preview {
                command: Some("less {}".to_owned()),
                size: None,
            }),
            vec![
                "--delimiter=\t".to_owned(),
                "--with-nth=1".to_owned(),
                "--nth=1".to_owned(),
                "--preview=less {2}".to_owned(),
            ]
        );
    }

    #[test]
    fn includes_snippet_paths_only_when_previewing() {
        let snippets = [Snippet {
            name: "ai/prompt".to_owned(),
            path: "ai/prompt.md".to_owned(),
        }];
        let root = Path::new("/home/user/.snip");
        assert_eq!(
            picker_input(root, &snippets, true),
            "ai/prompt\t/home/user/.snip/ai/prompt.md\n"
        );
        assert_eq!(picker_input(root, &snippets, false), "ai/prompt\n");
    }

    #[test]
    fn extracts_the_snippet_name_from_selection() {
        assert_eq!(
            selected_name("ai/prompt\t/home/user/.snip/ai/prompt.md\n"),
            Some("ai/prompt".to_owned())
        );
        assert_eq!(selected_name("signature\n"), Some("signature".to_owned()));
        assert_eq!(selected_name("\n"), None);
        assert_eq!(selected_name(""), None);
    }
}
