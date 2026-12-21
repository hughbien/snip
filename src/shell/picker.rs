use std::io::{self, IsTerminal, Write};
use std::process::{Command, Stdio};

pub fn pick(names: &[String]) -> Result<Option<String>, String> {
    if !io::stdin().is_terminal() {
        return Err("cannot open picker without a terminal".to_owned());
    }

    let mut child = Command::new("fzf")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run fzf: {error}"))?;

    let write_result = match child.stdin.take() {
        Some(mut stdin) => {
            let mut input = String::new();
            for name in names {
                input.push_str(name);
                input.push('\n');
            }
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
    let selected = stdout.trim_end_matches(['\r', '\n']).to_owned();
    if selected.is_empty() {
        Ok(None)
    } else {
        Ok(Some(selected))
    }
}

fn describe_status(status: &std::process::ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit status {code}"),
        None => "a signal".to_owned(),
    }
}
