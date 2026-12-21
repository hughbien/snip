use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::{Builder, TempPath};

use snip_core::drafts_equal;

pub struct Draft {
    path: TempPath,
    bytes: Vec<u8>,
}

impl Draft {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn keep(self) -> PathBuf {
        let path = self.path.to_path_buf();
        match self.path.keep() {
            Ok(path) => path,
            Err(error) => {
                std::mem::forget(error.path);
                path
            }
        }
    }
}

pub enum EditOutcome {
    Cancelled,
    Changed(Draft),
}

pub fn edit(original: &[u8], source: &Path) -> Result<EditOutcome, String> {
    let editor = std::env::var("EDITOR").map_err(|_| "EDITOR is not set".to_owned())?;
    let words = split_command(&editor);
    let Some((program, arguments)) = words.split_first() else {
        return Err("EDITOR is empty".to_owned());
    };

    let suffix = source
        .extension()
        .map(|extension| format!(".{}", extension.to_string_lossy()))
        .unwrap_or_default();

    let mut file = Builder::new()
        .prefix("snip-")
        .suffix(&suffix)
        .tempfile()
        .map_err(|error| format!("cannot create draft: {error}"))?;
    {
        let handle = file.as_file_mut();
        handle
            .write_all(original)
            .map_err(|error| format!("cannot write draft: {error}"))?;
        handle
            .flush()
            .map_err(|error| format!("cannot write draft: {error}"))?;
    }
    let path = file.into_temp_path();

    let mut command = Command::new(program);
    command.args(arguments).arg(&path);
    attach_terminal(&mut command);
    let status = command
        .status()
        .map_err(|error| format!("cannot run editor '{program}': {error}"))?;
    if !status.success() {
        return Err(format!("editor failed with {}", describe_status(&status)));
    }

    let saved = fs::read(&path)
        .map_err(|error| format!("cannot read edited draft at {}: {error}", path.display()))?;
    if std::str::from_utf8(&saved).is_err() {
        return Err("edited draft is not valid UTF-8".to_owned());
    }
    if drafts_equal(original, &saved) {
        return Ok(EditOutcome::Cancelled);
    }

    Ok(EditOutcome::Changed(Draft { path, bytes: saved }))
}

fn attach_terminal(command: &mut Command) {
    #[cfg(unix)]
    {
        use std::fs::OpenOptions;
        use std::os::fd::AsFd;
        use std::process::Stdio;

        if let Ok(tty) = OpenOptions::new().read(true).write(true).open("/dev/tty")
            && let (Ok(stdout), Ok(stderr)) = (tty.try_clone(), tty.try_clone())
        {
            command
                .stdin(Stdio::from(tty))
                .stdout(Stdio::from(stdout))
                .stderr(Stdio::from(stderr));
            return;
        }

        if let Ok(stderr) = std::io::stderr().as_fd().try_clone_to_owned() {
            command.stdout(Stdio::from(stderr));
        }
    }

    #[cfg(not(unix))]
    {
        let _ = command;
    }
}

fn describe_status(status: &std::process::ExitStatus) -> String {
    match status.code() {
        Some(code) => format!("exit status {code}"),
        None => "a signal".to_owned(),
    }
}

fn split_command(input: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut in_word = false;
    let mut quote = None;
    let mut characters = input.chars();

    while let Some(character) = characters.next() {
        if let Some(delimiter) = quote {
            if character == delimiter {
                quote = None;
            } else if delimiter == '"' && character == '\\' {
                if let Some(next) = characters.next() {
                    current.push(next);
                    in_word = true;
                }
            } else {
                current.push(character);
                in_word = true;
            }
            continue;
        }

        match character {
            '\'' | '"' => {
                quote = Some(character);
                in_word = true;
            }
            '\\' => {
                if let Some(next) = characters.next() {
                    current.push(next);
                    in_word = true;
                }
            }
            character if character.is_whitespace() => {
                if in_word {
                    words.push(std::mem::take(&mut current));
                    in_word = false;
                }
            }
            character => {
                current.push(character);
                in_word = true;
            }
        }
    }

    if in_word {
        words.push(current);
    }
    words
}
