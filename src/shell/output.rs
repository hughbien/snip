use std::io::{self, Write};
use std::process::{Command, Stdio};

pub fn write_stdout(bytes: &[u8]) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    match stdout.write_all(bytes).and_then(|()| stdout.flush()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(format!("cannot write to stdout: {error}")),
    }
}

pub fn copy_to_clipboard(bytes: &[u8]) -> Result<(), String> {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("cannot run pbcopy: {error}"))?;

    let write_result = match child.stdin.take() {
        Some(mut stdin) => {
            let result = stdin.write_all(bytes).and_then(|()| stdin.flush());
            drop(stdin);
            result
        }
        None => Ok(()),
    };

    let output = child
        .wait_with_output()
        .map_err(|error| format!("cannot wait for pbcopy: {error}"))?;

    if !output.status.success() {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        let status = match output.status.code() {
            Some(code) => format!("exit status {code}"),
            None => "a signal".to_owned(),
        };
        return Err(if detail.is_empty() {
            format!("pbcopy failed with {status}")
        } else {
            format!("pbcopy failed with {status}: {detail}")
        });
    }

    if let Err(error) = write_result
        && error.kind() != io::ErrorKind::BrokenPipe
    {
        return Err(format!("cannot write to pbcopy: {error}"));
    }

    Ok(())
}
