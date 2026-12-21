use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use assert_cmd::cargo::cargo_bin_cmd;
use predicates::str::contains;
use tempfile::TempDir;

struct Fixture {
    _temp: TempDir,
    home: PathBuf,
    tools: PathBuf,
    tmpdir: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let home = temp.path().join("home");
        let tools = temp.path().join("bin");
        let tmpdir = temp.path().join("tmp");
        fs::create_dir_all(home.join(".snip")).unwrap();
        fs::create_dir_all(&tools).unwrap();
        fs::create_dir_all(&tmpdir).unwrap();
        Self {
            _temp: temp,
            home,
            tools,
            tmpdir,
        }
    }

    fn snippet_path(&self, relative: &str) -> PathBuf {
        self.home.join(".snip").join(relative)
    }

    fn write_snippet(&self, relative: &str, contents: &str) {
        let path = self.snippet_path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn write_bytes(&self, relative: &str, contents: &[u8]) {
        let path = self.snippet_path(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn write_config(&self, contents: &str) {
        fs::write(self.home.join(".snip").join("config.toml"), contents).unwrap();
    }

    fn write_tool(&self, name: &str, body: &str) -> PathBuf {
        let path = self.tools.join(name);
        fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
        let mut permissions = fs::metadata(&path).unwrap().permissions();
        permissions.set_mode(0o755);
        fs::set_permissions(&path, permissions).unwrap();
        path
    }

    fn command(&self) -> assert_cmd::Command {
        let mut command = cargo_bin_cmd!();
        let inherited = env::var_os("PATH").unwrap_or_default();
        let mut paths = vec![self.tools.clone()];
        paths.extend(env::split_paths(&inherited));
        let path = env::join_paths(paths).unwrap();
        command
            .env("HOME", &self.home)
            .env("TMPDIR", &self.tmpdir)
            .env("PATH", path)
            .env_remove("SNIP_COMPLETE")
            .env_remove("EDITOR");
        command
    }

    fn draft_files(&self) -> Vec<PathBuf> {
        fs::read_dir(&self.tmpdir)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect()
    }
}

fn write_pbcopy(fixture: &Fixture, exit_code: i32) {
    fixture.write_tool(
        "pbcopy",
        &format!("cat > \"$PBCOPY_DEST\"\nexit {exit_code}"),
    );
}

#[test]
fn lists_sorted_names_and_skips_hidden_and_config() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "sig");
    fixture.write_snippet("email/welcome.md", "welcome");
    fixture.write_snippet("prog/rust/cli.md", "cli");
    fixture.write_snippet("prog/rust/error.rs", "error");
    fixture.write_snippet(".hidden", "hidden");
    fixture.write_snippet(".secret/file.md", "secret");
    fixture.write_snippet("config.toml", "setting = true");

    fixture
        .command()
        .arg("--list")
        .assert()
        .success()
        .stdout("email/welcome\nprog/rust/cli\nprog/rust/error\nsignature\n")
        .stderr("");

    fixture
        .command()
        .arg("-l")
        .assert()
        .success()
        .stdout("email/welcome\nprog/rust/cli\nprog/rust/error\nsignature\n")
        .stderr("");
}

#[test]
fn prints_selected_snippet_exactly() {
    let fixture = Fixture::new();
    fixture.write_snippet("notes.txt", "line one\nline two");
    fixture.write_snippet("example.test.rs", "fn main() {}");

    fixture
        .command()
        .arg("notes")
        .assert()
        .success()
        .stdout("line one\nline two")
        .stderr("");

    fixture
        .command()
        .arg("example.test")
        .assert()
        .success()
        .stdout("fn main() {}")
        .stderr("");
}

#[test]
fn duplicate_names_list_with_extensions_and_report_ambiguity() {
    let fixture = Fixture::new();
    fixture.write_snippet("prog/rust/cli.md", "markdown");
    fixture.write_snippet("prog/rust/cli.rs", "rust");
    fixture.write_snippet("prog/rust/error.rs", "error");

    fixture
        .command()
        .arg("--list")
        .assert()
        .success()
        .stdout("prog/rust/cli.md\nprog/rust/cli.rs\nprog/rust/error\n")
        .stderr("");

    fixture
        .command()
        .arg("prog/rust/cli")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("ambiguous"))
        .stderr(contains("prog/rust/cli.md"))
        .stderr(contains("prog/rust/cli.rs"));

    fixture
        .command()
        .arg("prog/rust/cli.md")
        .assert()
        .success()
        .stdout("markdown")
        .stderr("");

    fixture
        .command()
        .arg("prog/rust/cli.rs")
        .assert()
        .success()
        .stdout("rust")
        .stderr("");
}

#[test]
fn exact_filenames_take_precedence() {
    let fixture = Fixture::new();
    fixture.write_snippet("notes", "plain");
    fixture.write_snippet("notes.txt", "text");

    fixture
        .command()
        .arg("notes")
        .assert()
        .success()
        .stdout("plain")
        .stderr("");

    fixture
        .command()
        .arg("--list")
        .assert()
        .success()
        .stdout("notes\nnotes.txt\n")
        .stderr("");

    fixture
        .command()
        .arg("notes.txt")
        .assert()
        .success()
        .stdout("text")
        .stderr("");
}

#[test]
fn rejects_unknown_names_and_unsafe_paths() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "sig");
    fixture.write_bytes("bad.bin", &[0xff, 0xfe]);

    fixture
        .command()
        .arg("missing")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("missing"))
        .stderr(contains("not found"));

    fixture
        .command()
        .arg("../secret")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("invalid snippet name"));

    fixture
        .command()
        .arg("/etc/passwd")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("invalid snippet name"));

    fixture
        .command()
        .arg(".hidden")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("invalid snippet name"));

    fixture
        .command()
        .arg("bad")
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("UTF-8"));
}

#[test]
fn edit_prints_changed_draft_and_keeps_original() {
    let fixture = Fixture::new();
    fixture.write_snippet("prog/rust/error.rs", "original");
    let editor = fixture.write_tool("editor", "printf 'edited' > \"$1\"");

    fixture
        .command()
        .env("EDITOR", editor)
        .args(["prog/rust/error", "--edit"])
        .assert()
        .success()
        .stdout("edited")
        .stderr("");

    assert_eq!(
        fs::read_to_string(fixture.snippet_path("prog/rust/error.rs")).unwrap(),
        "original"
    );
    assert!(fixture.draft_files().is_empty());
}

#[test]
fn edit_reopens_draft_when_editor_replaces_file() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "original");
    let editor = fixture.write_tool("editor", "rm -f \"$1\"\nprintf 'replaced' > \"$1\"");

    fixture
        .command()
        .env("EDITOR", editor)
        .args(["--edit", "signature"])
        .assert()
        .success()
        .stdout("replaced")
        .stderr("");

    assert_eq!(
        fs::read_to_string(fixture.snippet_path("signature.txt")).unwrap(),
        "original"
    );
    assert!(fixture.draft_files().is_empty());
}

#[test]
fn unchanged_edit_cancels_without_output_or_copy() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "same");
    let editor = fixture.write_tool("editor", ":");
    write_pbcopy(&fixture, 0);
    let copy_destination = fixture.home.join("clipboard");

    fixture
        .command()
        .env("EDITOR", editor)
        .env("PBCOPY_DEST", &copy_destination)
        .args(["--edit", "--copy", "signature"])
        .assert()
        .success()
        .stdout("")
        .stderr("");

    assert!(!copy_destination.exists());
    assert!(fixture.draft_files().is_empty());
}

#[test]
fn editor_failure_is_reported_and_cleans_up() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "same");
    let editor = fixture.write_tool("editor", "exit 7");
    write_pbcopy(&fixture, 0);
    let copy_destination = fixture.home.join("clipboard");

    fixture
        .command()
        .env("EDITOR", editor)
        .env("PBCOPY_DEST", &copy_destination)
        .args(["--edit", "--copy", "signature"])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("editor"));

    assert!(!copy_destination.exists());
    assert!(fixture.draft_files().is_empty());
}

#[test]
fn missing_editor_is_reported() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "same");

    fixture
        .command()
        .args(["--edit", "signature"])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("EDITOR"));
}

#[test]
fn copy_sends_bytes_to_pbcopy_and_leaves_stdout_empty() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "copied text");
    write_pbcopy(&fixture, 0);
    let destination = fixture.home.join("clipboard");

    fixture
        .command()
        .env("PBCOPY_DEST", &destination)
        .args(["--copy", "signature"])
        .assert()
        .success()
        .stdout("")
        .stderr("");

    assert_eq!(fs::read_to_string(destination).unwrap(), "copied text");
    assert!(fixture.draft_files().is_empty());
}

#[test]
fn copy_failure_keeps_edited_draft_and_reports_path() {
    let fixture = Fixture::new();
    fixture.write_snippet("email/welcome.md", "original");
    let editor = fixture.write_tool("editor", "printf 'changed' > \"$1\"");
    write_pbcopy(&fixture, 1);
    let destination = fixture.home.join("clipboard");

    let assertion = fixture
        .command()
        .env("EDITOR", editor)
        .env("PBCOPY_DEST", &destination)
        .args(["--edit", "--copy", "email/welcome"])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("pbcopy"));

    let drafts = fixture.draft_files();
    assert_eq!(drafts.len(), 1);
    let draft = &drafts[0];
    assert_eq!(draft.extension().unwrap(), "md");
    assert_eq!(fs::read_to_string(draft).unwrap(), "changed");
    assertion.stderr(contains(draft.display().to_string()));

    assert_eq!(
        fs::read_to_string(fixture.snippet_path("email/welcome.md")).unwrap(),
        "original"
    );
}

#[test]
fn copy_failure_without_edit_reports_error() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "sig");
    write_pbcopy(&fixture, 1);
    let destination = fixture.home.join("clipboard");

    fixture
        .command()
        .env("PBCOPY_DEST", &destination)
        .args(["--copy", "signature"])
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("pbcopy"));

    assert!(fixture.draft_files().is_empty());
}

#[test]
fn picker_without_a_terminal_reports_an_error() {
    let fixture = Fixture::new();
    fixture.write_snippet("signature.txt", "sig");

    fixture
        .command()
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("terminal"));
}

#[test]
fn invalid_config_is_reported() {
    let fixture = Fixture::new();
    fixture.write_config("[preview\n");

    fixture
        .command()
        .assert()
        .failure()
        .stdout("")
        .stderr(contains("invalid config.toml"));
}

#[test]
fn help_and_version_go_to_stdout() {
    for flag in ["-h", "--help"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(contains(concat!("Usage: ", env!("CARGO_PKG_NAME"))))
            .stdout(contains("[NAME]"))
            .stderr("");
    }
    for flag in ["-V", "--version"] {
        cargo_bin_cmd!()
            .arg(flag)
            .assert()
            .success()
            .stdout(concat!(
                env!("CARGO_PKG_NAME"),
                " ",
                env!("CARGO_PKG_VERSION"),
                "\n"
            ))
            .stderr("");
    }
}

#[test]
fn invalid_arguments_report_usage_errors_on_stderr() {
    for args in [&["--unknown"][..], &[""], &["Ada", "Grace"]] {
        cargo_bin_cmd!()
            .args(args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(contains("error:"));
    }
}

#[test]
fn completion_outputs_registration_and_snippet_names() {
    let fixture = Fixture::new();
    fixture.write_snippet("email/welcome.md", "welcome");
    fixture.write_snippet("prog/rust/cli.md", "cli");
    fixture.write_snippet("prog/rust/cli.rs", "rust");
    fixture.write_snippet("prog/rust/error.rs", "error");

    fixture
        .command()
        .env("SNIP_COMPLETE", "bash")
        .assert()
        .success()
        .stdout(contains("SNIP_COMPLETE"))
        .stdout(contains("snip"));

    fixture
        .command()
        .env("SNIP_COMPLETE", "bash")
        .env("_CLAP_COMPLETE_INDEX", "1")
        .args(["--", "snip", "prog/rust/"])
        .assert()
        .success()
        .stdout(contains("prog/rust/cli.md"))
        .stdout(contains("prog/rust/cli.rs"))
        .stdout(contains("prog/rust/error"));
}
