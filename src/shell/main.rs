#![forbid(unsafe_code)]

mod completion;
mod editor;
mod output;
mod picker;
mod store;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, Parser, builder::NonEmptyStringValueParser};
use clap_complete::ArgValueCandidates;

use snip_core::name::{Lookup, parse_request, resolve_name};

use editor::EditOutcome;

#[derive(Parser)]
#[command(
    version,
    about = "Find reusable text snippets",
    after_help = concat!("Example: ", env!("CARGO_PKG_NAME"), " prog/rust/cli")
)]
struct Cli {
    /// Print sorted snippet names and exit
    #[arg(short, long)]
    list: bool,

    /// Copy the result with pbcopy on macOS and leave stdout empty
    #[arg(short, long)]
    copy: bool,

    /// Open a temporary copy in $EDITOR before printing or copying
    #[arg(short, long)]
    edit: bool,

    /// Snippet name to read
    #[arg(
        value_parser = NonEmptyStringValueParser::new(),
        add = ArgValueCandidates::new(completion::snippet_candidates)
    )]
    name: Option<String>,
}

struct AppError {
    message: String,
    draft_path: Option<PathBuf>,
}

impl AppError {
    fn message(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            draft_path: None,
        }
    }
}

struct Target {
    relative: String,
    path: PathBuf,
}

fn main() -> ExitCode {
    completion::handle_completion(Cli::command);
    let cli = Cli::parse();

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {}", env!("CARGO_PKG_NAME"), error.message);
            if let Some(path) = error.draft_path {
                eprintln!(
                    "{}: draft kept at {}",
                    env!("CARGO_PKG_NAME"),
                    path.display()
                );
            }
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), AppError> {
    let root = store::snippet_root().map_err(AppError::message)?;

    if cli.list {
        let snippets = store::list_snippets(&root).map_err(AppError::message)?;
        let mut listing = String::new();
        for snippet in snippets {
            listing.push_str(&snippet.name);
            listing.push('\n');
        }
        return output::write_stdout(listing.as_bytes()).map_err(AppError::message);
    }

    let target = if let Some(requested) = cli.name {
        resolve_requested(&root, &requested)?
    } else {
        let snippets = store::list_snippets(&root).map_err(AppError::message)?;
        let names: Vec<String> = snippets
            .iter()
            .map(|snippet| snippet.name.clone())
            .collect();
        let Some(picked) = picker::pick(&names).map_err(AppError::message)? else {
            return Ok(());
        };
        let snippet = snippets
            .into_iter()
            .find(|snippet| snippet.name == picked)
            .ok_or_else(|| AppError::message(format!("fzf selected unknown snippet '{picked}'")))?;
        Target {
            path: root.join(&snippet.path),
            relative: snippet.path,
        }
    };

    let original = store::read_snippet(&root, &target.relative).map_err(AppError::message)?;
    let edited = if cli.edit {
        match editor::edit(&original, &target.path).map_err(AppError::message)? {
            EditOutcome::Cancelled => return Ok(()),
            EditOutcome::Changed(draft) => Some(draft),
        }
    } else {
        None
    };

    let final_bytes = edited
        .as_ref()
        .map(editor::Draft::bytes)
        .unwrap_or(&original);

    if cli.copy {
        match output::copy_to_clipboard(final_bytes) {
            Ok(()) => Ok(()),
            Err(message) => Err(AppError {
                message,
                draft_path: edited.map(editor::Draft::keep),
            }),
        }
    } else {
        output::write_stdout(final_bytes).map_err(AppError::message)
    }
}

fn resolve_requested(root: &std::path::Path, requested: &str) -> Result<Target, AppError> {
    let request = parse_request(requested).map_err(|error| {
        AppError::message(format!("invalid snippet name '{requested}': {error}"))
    })?;
    let filenames = store::list_directory(root, &request.parent).map_err(AppError::message)?;

    match resolve_name(&request.leaf, &filenames) {
        Lookup::Found(filename) => {
            let relative = join_relative(&request.parent, &filename);
            Ok(Target {
                path: root.join(&relative),
                relative,
            })
        }
        Lookup::Ambiguous(matches) => {
            let names: Vec<String> = matches
                .iter()
                .map(|filename| join_relative(&request.parent, filename))
                .collect();
            Err(AppError::message(format!(
                "ambiguous snippet '{requested}': matches {}",
                names.join(", ")
            )))
        }
        Lookup::Missing => {
            let message = match suggest_snippet(root, requested) {
                Some(suggestion) => {
                    format!("unknown snippet '{requested}': not found; did you mean {suggestion}?")
                }
                None => format!("unknown snippet '{requested}': not found"),
            };
            Err(AppError::message(message))
        }
    }
}

fn suggest_snippet(root: &std::path::Path, requested: &str) -> Option<String> {
    let snippets = store::list_snippets(root).ok()?;
    snippets
        .into_iter()
        .find(|snippet| snippet.name.contains(requested) || snippet.path.contains(requested))
        .map(|snippet| snippet.name)
}

fn join_relative(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}
