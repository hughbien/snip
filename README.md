# `snip`

`snip` finds reusable text snippets in `~/.snip/`. Keep AI prompts in Markdown, Rust examples
in `.rs` files, and email replies in plain text. Pick a snippet by name or fuzzy search, edit
a temporary copy if needed, and send the text to stdout or the clipboard.

## Install

To build the current binary, install Rust, Cargo, and Make. Choose a directory on your `PATH`
for `INSTALL_DIR`.

```sh
git clone https://github.com/hughbien/snip
cd snip
make install INSTALL_DIR="$HOME/.local/bin"
snip --help
```

## Usage

```sh
snip                             # Pick a snippet and print it
snip --list                      # List names for scripts and coding agents
snip | pbcopy                    # Pipe the selected text to pbcopy on macOS
snip --copy                      # Pick a snippet and copy it on macOS
snip prog/rust/cli               # Print ~/.snip/prog/rust/cli.md
snip prog/rust/error --edit      # Edit a temporary .rs file and print the result
snip --edit --copy email/welcome # Customize a welcome email and copy it
```

### Store snippets

Store one snippet per UTF-8 text file. Files can have any extension or none at all. Use the
path relative to `~/.snip/` and omit just the last extension. For example, `snip prog/rust/error`
reads `prog/rust/error.rs`, and `snip example.test` reads `example.test.rs`.

```text
~/.snip/
├── config.toml
├── signature.txt
├── email/
│   └── welcome.md
└── prog/
    └── rust/
        ├── cli.md
        └── error.rs
```

`snip` skips hidden files, hidden directories, and the optional `~/.snip/config.toml` used for
settings. No configuration is required.

### Find a snippet

Run `snip` to open the [fzf](https://github.com/junegunn/fzf) picker. Type `rust/cl` to narrow
the list to `prog/rust/cli`. Press Enter to select it or Esc to cancel.

Use `snip -l` or `snip --list` to print the names in sorted order, one per line. Pass any listed
name to read that snippet. Both operations work without `fzf` or an interactive terminal.

```console
$ snip -l
email/welcome
prog/rust/cli
prog/rust/error
signature

$ snip prog/rust/cli
Review this Rust CLI for errors that could break a shell pipeline.
```

By default, stdout contains only the selected snippet's text, with whitespace intact. The picker and
editor use the terminal, so you can pipe stdout to another command. An unknown name or an attempt
to open the picker without a terminal produces an error on stderr and a nonzero exit status.

### Preview snippets

The picker can show a preview of the highlighted snippet using `fzf`'s preview window. Set
`command` and optionally `size` in `~/.snip/config.toml`:

```toml
[preview]
command = "bat --style=numbers --color=always --line-range :500 {}"
size = "right:50%"
```

`fzf` replaces `{}` with the highlighted snippet's file path. `size` uses `fzf`'s
`--preview-window` syntax. Both settings are optional; when both are unset, `snip` starts `fzf`
without preview options. If `bat` is not installed, use `command = "less {}"` for a basic preview.

### Resolve duplicate names

You can always include the extension. If you add `cli.rs` alongside `cli.md` in `prog/rust/`,
the short name becomes ambiguous.

| Command | Result |
|---------|--------|
| `snip prog/rust/cli` | Report both matches on stderr and exit with a nonzero status. |
| `snip prog/rust/cli.md` | Print the Markdown prompt. |
| `snip prog/rust/cli.rs` | Print the Rust code. |

`--list`, the picker, and Tab completion all show `prog/rust/cli.md` and `prog/rust/cli.rs` in
this case. Other names stay short. An exact filename takes precedence. If you have both `notes`
and `notes.txt`, `snip notes` reads the file without an extension.

### Options

| Short | Long | Action |
|-------|------|--------|
| `-l` | `--list` | Print sorted snippet names and exit. |
| `-c` | `--copy` | Copy the result with `pbcopy` on macOS and leave stdout empty. |
| `-e` | `--edit` | Open a temporary copy in `$EDITOR` before printing or copying. |
| `-h` | `--help` | Show usage and options. |
| `-V` | `--version` | Print the version. |

### Edit a temporary copy

With `--edit`, the temporary copy keeps the original extension so your editor can recognize the
file type. For example, `snip prog/rust/error --edit` opens a Rust draft ending in `.rs`.

Save your changes and close the editor to print or copy the draft. The original file stays
unchanged. Quit without saving to cancel. An unchanged draft also counts as a cancellation,
even if you saved it. Omit `--edit` to use the original text as written.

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

### Vim and fzf.vim

The `:Snip` and `:SnipCopy` pickers require
[fzf.vim](https://github.com/junegunn/fzf.vim) and `fzf`. Copy `contrib/vim/plugin/snip.vim` to
`~/.vim/plugin/snip.vim`, or add the repository's `contrib/vim` directory to Vim's `runtimepath`.

| Command | Action |
|---------|--------|
| `:Snip` | Pick a snippet with fzf.vim and insert it below the cursor. |
| `:Snip NAME` | Insert snippet `NAME` without the picker. |
| `:SnipList` | Echo the sorted snippet names. |
| `:SnipCopy` | Pick a snippet with fzf.vim and copy it with `pbcopy` on macOS. |
| `:SnipCopy NAME` | Copy snippet `NAME` with `pbcopy` on macOS without the picker. |

In Insert mode, press **Ctrl-J** to select the next `{{ placeholder }}` in the buffer. Type to
replace it, including the braces, or press Ctrl-J again to skip it. After the last placeholder,
Ctrl-J wraps around to the first remaining placeholder.

The picker uses `snip --list` and then runs `snip NAME` or `snip --copy NAME`, so `snip` itself
never needs a terminal. `:Snip` does not read `[preview]` from `~/.snip/config.toml`; it previews
the highlighted snippet with `snip -- {}`. When the buffer is empty or contains a single
whitespace-only line, `:Snip` and `:Snip NAME` replace that line instead of leaving a blank line
above the snippet. Set `g:snip_command` if Vim does not find `snip` on its `PATH`:

```vim
let g:snip_command = expand('~/.local/bin/snip')
nnoremap <leader>s :Snip<CR>
```

`:r !snip` with no name also fails because `:read !` does not provide a terminal for the picker.
Use `:r !snip NAME` for a named snippet, or `:Snip` when you want to pick.

### Shell tab completion

Put `snip` on your `PATH` and add one line for your shell.

For Bash, add this to `~/.bashrc` or `~/.bash_profile`.

```bash
eval "$(SNIP_COMPLETE=bash snip)"
```

For Zsh, add this to `~/.zshrc` after
[`compinit`](https://zsh.sourceforge.io/Doc/Release/Completion-System.html#Use-of-compinit).

```zsh
eval "$(SNIP_COMPLETE=zsh snip)"
```

Start a new shell or run the line in your current session. Type `snip prog/rust/er` and press
Tab to complete `prog/rust/error`. Try `snip --co` to complete `--copy`. Each time you complete a
name, `snip` checks the same files as `--list`, so new snippets appear without a shell restart.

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

### First release decisions

- **Keep names short.** Omit the last extension when the name is unique. Report ambiguous
  names with all matching paths so callers can choose the file explicitly.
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

## Architecture

One [Cargo package](Cargo.toml) builds two crates. The `snip` binary parses arguments with clap
and handles files, the terminal, and child processes. The `snip_core` library takes paths and
bytes as inputs so its rules can be tested without a filesystem or editor. Clippy enforces
the library's [I/O restrictions](clippy.toml).

### Project structure

The tree shows the project layout.

```text
snip/
├── Cargo.toml
├── Makefile
├── clippy.toml
├── src/
│   ├── core/
│   │   ├── lib.rs        # Compare drafts and expose the library API
│   │   └── name.rs       # Resolve names and disambiguate matches
│   └── shell/
│       ├── main.rs       # Parse flags with clap, run the command, and set the exit status
│       ├── completion.rs # Register shell completion and suggest flags and snippet names
│       ├── store.rs      # List directory entries and read the selected file
│       ├── picker.rs     # Pass names to fzf and capture the selection
│       ├── editor.rs     # Preserve the draft extension and wait for $EDITOR
│       └── output.rs     # Write to stdout or run pbcopy
└── tests/
    └── cli.rs            # Exercise the binary with a temporary snippet directory
```

### How it works

1. **Resolve a supplied name.** Keep reads inside `~/.snip/` and reject absolute paths and `..`
   components. For `snip prog/rust/cli`, `store.rs` lists only `~/.snip/prog/rust/`. In `snip_core`,
   look for the exact filename first. Otherwise, compare `cli` with each filename after removing
   its last extension. Report missing or ambiguous names on stderr. Read only the selected file
   and validate its contents as UTF-8.
2. **Share discovery.** Walk `~/.snip/` for listing, picking, and name completion. Apply the same
   exclusions as direct lookup. Have `snip_core` produce sorted names that resolve back to the
   original paths. Print them for `--list` or pass them to `fzf`. Stop if the user cancels.
3. **Edit a private copy.** For `--edit`, write the original bytes to a temporary file with the
   same extension. Wait for `$EDITOR` to exit successfully, then reopen the draft by path because
   an editor may replace the file on save. Compare the saved bytes with the original bytes in
   memory. Cancel if they match.
4. **Deliver the result.** Keep the picker and editor on the terminal and diagnostics on stderr.
   Write the final bytes to stdout without adding a newline. For `--copy`, send them to `pbcopy`
   instead. Check its exit status before deleting the draft. If copying fails, keep any edited
   draft and report its path on stderr.

Handle `SNIP_COMPLETE` in `completion.rs` before parsing a normal command. Use `clap_complete`
for dynamic completion. At shell startup, print only the registration script for `eval`. On Tab,
get flags from clap and snippet names from the same discovery code as `--list`. Return names
as data so the shell preserves spaces and never evaluates snippet text.

Unit-test name resolution and draft comparison in `snip_core`. In `tests/cli.rs`, give the child
process a temporary home and stand-ins for `fzf`, `$EDITOR`, and `pbcopy`. Check stdout, stderr,
exit status, and draft cleanup without touching the user's snippets or clipboard.

### Sequence diagram

A supplied name limits the search to one directory. With no name, `snip` searches the whole
collection. The diagram assumes the user completes selection and saves any edits.

```mermaid
sequenceDiagram
    participant Caller
    participant S as snip
    participant C as snip_core
    participant F as Files
    participant T as External tools

    Caller->>S: snip [options] [name]
    alt Name supplied
        S->>F: List the parent directory
        F-->>S: Filenames
        S->>C: Resolve the requested name
        C-->>S: Matching paths
        break Missing or ambiguous name
            S-->>Caller: Error on stderr
        end
    else No name supplied
        S->>F: Walk ~/.snip/
        F-->>S: Relative file paths
        S->>C: Disambiguate and sort names
        C-->>S: Names and paths
        break Listing or completing names
            S-->>Caller: Names or completion candidates
        end
        S->>T: Pass names to fzf
        T-->>S: Selected name
    end
    S->>F: Read selected file
    F-->>S: Original bytes
    opt --edit
        S->>F: Write draft with original extension
        S->>T: Open draft in $EDITOR
        T-->>S: Editor exits successfully
        S->>F: Reopen draft
        F-->>S: Saved bytes
        S->>C: Compare with original
        C-->>S: Draft changed
    end
    alt --copy
        S->>T: Pipe final bytes to pbcopy
        T-->>S: Exit status
        break Copy failed
            S-->>Caller: Error and any saved draft path on stderr
        end
    else Default output
        S-->>Caller: Final bytes on stdout
    end
    opt Draft exists
        S->>F: Remove temporary copy
    end
```
