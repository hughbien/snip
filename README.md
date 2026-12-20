# `snip`

`snip` finds reusable text snippets in `~/.snip/`. Store AI prompts, code examples, and email
replies as Markdown files. Pick a snippet by name or fuzzy search, edit a temporary copy if
needed, and send the text to stdout or the clipboard.

**This project is in the design stage.** The current binary prints a greeting and supports
`--help` and `--version`. The [proposed usage](#proposed-usage) describes the planned CLI.

## Install

To build the current binary, install Rust, Cargo, and Make. Choose a directory on your `PATH`
for `INSTALL_DIR`.

```sh
git clone https://github.com/hughbien/snip
cd snip
make install INSTALL_DIR="$HOME/.local/bin"
snip --help
```

## Proposed usage

```sh
snip                             # Pick a snippet and print it
snip --list                      # List names for scripts and coding agents
snip | pbcopy                    # Pipe the selected text to pbcopy on macOS
snip --copy                      # Pick a snippet and copy it on macOS
snip prog/rust/cli               # Print ~/.snip/prog/rust/cli.md
snip prog/rust/cli --edit        # Edit a temporary copy and print the result
snip --edit --copy email/welcome # Customize a welcome email and copy it
```

### Store snippets

Each `.md` file under `~/.snip/` is one snippet. Its name is its relative path without the
`.md` extension. This directory contains three snippets.

```text
~/.snip/
├── config.toml
├── signature.md
├── email/
│   └── welcome.md
└── prog/
    └── rust/
        └── cli.md
```

Use `signature`, `email/welcome`, or `prog/rust/cli` to select one directly. The optional
`config.toml` is reserved for future settings. No configuration is required.

### Find a snippet

Run `snip` to open the [fzf](https://github.com/junegunn/fzf) picker. Type `rust/cl` to narrow
the list to `prog/rust/cli`. Press Enter to select it or Esc to cancel.

Use `snip -l` or `snip --list` to print the names in sorted order, one per line. Pass any listed
name to read that snippet. Both operations work without `fzf` or an interactive terminal.

```console
$ snip -l
email/welcome
prog/rust/cli
signature

$ snip prog/rust/cli
Review this Rust CLI for errors that could break a shell pipeline.
```

By default, stdout contains only the selected snippet's text, with whitespace intact. The picker and
editor use the terminal, so you can pipe stdout to another command. An unknown name or an attempt
to open the picker without a terminal produces an error on stderr and a nonzero exit status.

### Options

| Short | Long | Action |
|-------|------|--------|
| `-l` | `--list` | Print sorted snippet names and exit. |
| `-c` | `--copy` | Copy the result with `pbcopy` on macOS and leave stdout empty. |
| `-e` | `--edit` | Open a temporary Markdown copy in `$EDITOR` before printing or copying. |
| `-h` | `--help` | Show usage and options. |
| `-V` | `--version` | Print the version. |

### Edit a temporary copy

With `--edit`, save your changes and close the editor to print or copy the draft. The original
file stays unchanged. Quit without saving to cancel. An unchanged draft also counts as a
cancellation, even if you saved it. Omit `--edit` to use the original text as written.

In Vim, `:q!` cancels before the first save. After a save, `:q!` discards only subsequent edits.
Use [`:cq`](https://vimhelp.org/quickfix.txt.html#%3Acquit) to cancel even after saving.

On cancellation or editor failure, `snip` writes nothing to stdout and skips `pbcopy`.

If `snip --edit --copy` fails to copy the draft, it exits with a nonzero status and prints
the draft's path to stderr. The draft stays in the system temporary directory until the OS
cleans it up. Move it elsewhere if you need to keep it.

### Use with other tools

- In **Vim**, run `:r !snip signature` to
  [insert the text below the cursor](https://vimhelp.org/insert.txt.html#%3Ar%21).
  Use `:!snip --copy signature` to copy it without changing the buffer.
- If your **coding agent** opens drafts in Vim with Ctrl-G, use `:r !snip prog/rust/cli` there.
  Edit the prompt alongside the rest of your message, then save and quit. An agent with shell
  access can run `snip --list` to discover names, then `snip prog/rust/cli` to read one.
- To paste into a **web browser** on macOS, run `snip -e -c` in a terminal, pick a snippet,
  and customize it in your editor. Save and quit, then paste into the browser.

## Development

The current binary has no runtime dependencies to install.

### Development dependencies

- Rust and Cargo to build and test the CLI.
- `rustfmt` and Clippy to format and lint Rust code.
- `make` to run the targets below.
- `rumdl` on your `PATH` for `make md-fmt` and `make md-lint` only.

Cargo fetches required libraries. Commit the `Cargo.lock` file Cargo generates on the first build.

### Make targets

Run the CLI directly from the checkout with `make run ARGS=--help`.

| Make | Action |
|------|--------|
| `make build` | Build the debug binary. |
| `make release` | Build the release binary. |
| `make install` | Build and copy the release binary to `$INSTALL_DIR/snip`. |
| `make run` | Run the CLI. |
| `make test` | Run all tests. |
| `make check` | Run `cargo check --all-targets` by default. |
| `make fmt` | Format source and tests. |
| `make lint` | Check formatting and run Clippy with warnings treated as errors. |
| `make md-lint` | Run `rumdl check` to report Markdown issues without editing files. |
| `make md-fmt` | Run `rumdl check --fix` to fix Markdown issues in place. |
| `make verify` | Run `make lint` and `make test` for the entire project. |
| `make clean` | Remove build artifacts. |

Use `ARGS` to narrow the scope of `run`, `check`, `test`, `lint`, `fmt`, `md-lint`, and `md-fmt`.

## Architecture

One Cargo package builds two crates. The `snip` binary parses arguments with clap and handles
terminal I/O. The `snip_core` library holds the pure logic. Clippy checks the library against
the restricted APIs in [clippy.toml](clippy.toml).

### Project structure

```text
snip/
├── Cargo.toml
├── Makefile
├── clippy.toml
├── src/
│   ├── core/
│   │   └── lib.rs     # Pure logic and unit tests
│   └── shell/
│       └── main.rs    # Argument parsing, output, and exit codes
└── tests/
    └── cli.rs         # End-to-end CLI tests
```

## Design decisions and recommendations

### First release decisions

- **List names with `-l` or `--list`.** Scripts and agents can discover snippets without opening
  a picker or reading every snippet's contents.
- **Cancel unsaved edits.** Vim exits successfully on both `:q!` and `:wq`. Compare the draft
  with the original text to catch a discarded edit even when the editor reports success.
- **Keep drafts after a failed copy.** Report the path so the user can recover their work.
  Leave cleanup to the OS in this case. Remove the temporary copy after success or cancellation.

### Clipboard support

Start with macOS and call `pbcopy` directly for `--copy`. It comes with macOS, and waiting until
the snippet is ready keeps cancellation from clearing the clipboard. In `snip | pbcopy`, the
shell starts `pbcopy` before you pick anything.

Skip a clipboard setting in `config.toml` for now. Users can already pipe stdout to another
command. Revisit configuration if a custom command needs the same cancellation behavior.

The Rust crate [arboard](https://github.com/1Password/arboard) supports macOS, Windows, and
Linux. On Linux, [clipboard ownership](https://github.com/1Password/arboard#clipboard-ownership)
can cause copied text to disappear when the CLI exits. Test pasting after `snip` exits before
adopting `arboard` for Linux.

### Recommendations for the first release

- **Defer templating.** Keep `{{ variable }}` literal and use `--edit` for one-off changes.
  Add substitution when you need to fill the same value in several places or supply it from
  a script.
- **Skip frontmatter for now.** Start with searchable paths and an
  [fzf preview](https://github.com/junegunn/fzf#preview-window) of the file. A preview can
  show what a snippet does without a separate `description`. Add searchable `tags` if you often
  look for a topic that cuts across folders. Keep any future metadata out of the output.
- **Use `-c` or `--copy` for the clipboard.** The verb pairs well with `--edit`.
- **Require `fzf` only for the picker.** It already handles search, navigation, and previews.
  Consider building a picker if installing a second executable gets in the way.
- **Match names exactly.** If `snip rust/cl` worked today, adding `prog/rust/client.md`
  tomorrow could break a script or change its result. Use `rust/cl` in the picker. On a near
  miss, suggest the full name on stderr.
- **Use `-e` or `--edit` for temporary edits.** It tells you an editor will open. Both `--stage`
  and `--staging` suggest a draft you can retrieve later. If you also want a command to change
  the original, reserve `--edit` for that and call the temporary operation `--edit-copy`.
