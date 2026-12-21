# Snip

`snip` is a Rust CLI (edition 2024) for selecting reusable text snippets from `~/.snip/`. The CLI
implements the behavior documented in `README.md`: name lookup, listing, fzf picking, temporary
editing, clipboard copy, and shell completion. Keep `README.md` in sync when CLI behavior changes.

## Commands

Run these from the repository root. The Makefile wraps the Cargo commands.

- `make build`, `make release`, `make install INSTALL_DIR=/path` builds and copies the release
  binary to `$INSTALL_DIR/snip`.
- `make run ARGS=--help` runs the debug binary with the supplied arguments.
- `make check` runs `cargo check --all-targets`. Narrow with `ARGS=--lib`, `ARGS="--bin snip"`, or
  `ARGS="--test cli"`.
- `make test` runs all tests. Run one integration test with
  `make test ARGS="--test cli help_and_version_go_to_stdout -- --exact"`. Unit tests live in
  inline `#[cfg(test)]` modules.
- `make lint` runs `cargo fmt --all --check` and
  `cargo clippy --all-targets -- -D warnings`. Passing `ARGS` skips the format check and scopes
  Clippy to those Cargo arguments.
- `make fmt` formats all targets, or specific files with `ARGS=src/core/lib.rs tests/cli.rs`.
- `make verify` runs full `make lint` and `make test`, always ignoring `ARGS`.
- `make md-lint` and `make md-fmt` run `rumdl check` and `rumdl check --fix`. `rumdl` must be on
  `PATH` for these targets only; pass Markdown files with `ARGS` if needed.

Building requires Rust, Cargo, `rustfmt`, Clippy, and Make. Commit the generated `Cargo.lock`.

## Architecture and key paths

One Cargo package builds two crates:

- `snip_core` library (`src/core/lib.rs`, `src/core/name.rs`, `src/core/config.rs`): pure
  application logic. `name.rs` validates requests, resolves exact/stripped names, disambiguates
  duplicate names, and discovers sorted snippet names. `config.rs` parses `[preview]` settings from
  `config.toml`. `lib.rs` compares draft bytes. It takes paths, bytes, and other values as inputs
  and returns data; it must not perform I/O or access process, terminal, or clock state.
- `snip` binary (`src/shell/main.rs`): clap argument parsing, orchestration, stdout/stderr, and
  exit code. Modules: `store.rs` walks/reads `~/.snip/` and loads `config.toml`, `picker.rs` runs
  `fzf` with optional preview command/size, `editor.rs` creates and compares the temporary draft,
  `output.rs` writes stdout or runs `pbcopy`, and `completion.rs` handles `SNIP_COMPLETE` with
  `clap_complete` dynamic completion.
- `tests/cli.rs`: integration tests using `assert_cmd` and `predicates` against the built binary
  via `cargo_bin_cmd!`.
- `clippy.toml`: restricted macros, types, and methods used to keep side effects in the shell crate.

Core behavior contracts: skip hidden files/directories and root `config.toml` as snippets; read
root `config.toml` for `[preview]` settings (no command means no preview options are passed);
exact filenames win over extension-stripped names; ambiguous short names report all matches and
exit nonzero; write only result bytes to stdout with no added newline; diagnostics go to stderr
with nonzero exit; unchanged `--edit` drafts and picker cancellation exit successfully with no
output or copy; keep edited drafts on copy failure and print their path to stderr.

## Conventions and gotchas

- `Cargo.toml` allows the `disallowed_macros`, `disallowed_methods`, and `disallowed_types` Clippy
  lints package-wide, while `src/core/lib.rs` re-enables them with crate-level `#![deny(...)]`.
  Do not add `std::print*`, `std::fs::*`, `std::process::Command`, `std::io::stdout`,
  `std::env::*`, clock access, or clap parsing to `snip_core`; it will fail `make lint`. Pass
  those values in or return data instead.
- Both crates use `#![forbid(unsafe_code)]`.
- `make lint ARGS=...` skips the formatting check; run `make fmt` or lint without `ARGS` before
  finishing.
- The binary uses `ExitCode` and treats a `BrokenPipe` error while writing stdout as success. Keep
  that behavior when adding output paths.
- The picker requires a terminal on stdin; `fzf` exit codes 1 and 130 count as cancellation. With
  a preview command, feed `name<TAB>absolute_path` lines using `--delimiter`, `--with-nth=1`, and
  `--nth=1`; rewrite `{}` in the preview command to fzf field `{2}` so previews receive the path.
- The editor command is read from `EDITOR` and attached to `/dev/tty` when available so editor
  output does not leak into piped stdout.
- `SNIP_COMPLETE` completion is handled before normal clap parsing. Dynamic completion tests use
  `SNIP_COMPLETE=bash`, `_CLAP_COMPLETE_INDEX`, and arguments after `--`.
- `tests/cli.rs` uses a temporary `HOME`, `TMPDIR`, and fake `fzf`/`EDITOR`/`pbcopy` tools on
  `PATH` so tests never touch real snippets or the clipboard. Assert stdout, stderr, exit status,
  and draft cleanup.
