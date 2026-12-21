use std::collections::BTreeMap;
use std::fmt;
use std::path::{Component, Path};

/// A discovered snippet, with the name shown to users and its path relative to `~/.snip/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snippet {
    pub name: String,
    pub path: String,
}

/// A validated request split into its parent directory and filename.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub parent: String,
    pub leaf: String,
}

/// The result of matching a requested filename against one directory's entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Lookup {
    Found(String),
    Missing,
    Ambiguous(Vec<String>),
}

/// Reasons a requested name cannot be used to look up a snippet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestError {
    Empty,
    Absolute,
    ParentTraversal,
    Hidden,
    InvalidComponent,
    NotAFile,
}

impl fmt::Display for RequestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::Empty => "name is empty",
            Self::Absolute => "absolute paths are not allowed",
            Self::ParentTraversal => "`..` components are not allowed",
            Self::Hidden => "hidden files and directories are skipped",
            Self::InvalidComponent => "name is not valid UTF-8",
            Self::NotAFile => "name must refer to a file",
        };
        formatter.write_str(message)
    }
}

/// Return whether a relative path is an eligible snippet.
pub fn is_snippet_path(relative: &str) -> bool {
    if relative.is_empty() || relative == "config.toml" {
        return false;
    }

    let path = Path::new(relative);
    if path.is_absolute() {
        return false;
    }

    path.components().all(|component| match component {
        Component::Normal(part) => !part.to_string_lossy().starts_with('.'),
        _ => false,
    })
}

/// Remove only the last extension from a snippet path.
pub fn short_name(path: &str) -> String {
    let path = Path::new(path);
    let file_name = path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or(file_name);

    match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            parent.join(stem).to_string_lossy().into_owned()
        }
        _ => stem,
    }
}

/// Build sorted, disambiguated names for the given snippet paths.
pub fn discover(relative_paths: &[String]) -> Vec<Snippet> {
    let mut groups: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for path in relative_paths {
        if !is_snippet_path(path) {
            continue;
        }
        groups
            .entry(short_name(path))
            .or_default()
            .push(path.clone());
    }

    let mut snippets = Vec::new();
    for (name, mut paths) in groups {
        paths.sort();
        paths.dedup();

        if paths.len() == 1 {
            let path = paths.pop().expect("a group has at least one path");
            snippets.push(Snippet { name, path });
        } else {
            for path in paths {
                snippets.push(Snippet {
                    name: path.clone(),
                    path,
                });
            }
        }
    }

    snippets.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.path.cmp(&right.path))
    });
    snippets
}

/// Match a requested filename against file names from its parent directory.
pub fn resolve_name(requested: &str, filenames: &[String]) -> Lookup {
    if let Some(exact) = filenames
        .iter()
        .find(|filename| filename.as_str() == requested)
    {
        return Lookup::Found(exact.clone());
    }

    let mut matches: Vec<String> = filenames
        .iter()
        .filter(|filename| short_name(filename) == requested)
        .cloned()
        .collect();
    matches.sort();
    matches.dedup();

    match matches.len() {
        0 => Lookup::Missing,
        1 => Lookup::Found(matches.remove(0)),
        _ => Lookup::Ambiguous(matches),
    }
}

/// Validate a user-supplied snippet name and split it into parent and filename.
pub fn parse_request(input: &str) -> Result<Request, RequestError> {
    if input.is_empty() {
        return Err(RequestError::Empty);
    }

    let path = Path::new(input);
    if path.is_absolute() {
        return Err(RequestError::Absolute);
    }

    let mut components = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => {
                let part = part.to_str().ok_or(RequestError::InvalidComponent)?;
                if part.starts_with('.') {
                    return Err(RequestError::Hidden);
                }
                components.push(part.to_owned());
            }
            Component::CurDir => {}
            Component::ParentDir => return Err(RequestError::ParentTraversal),
            Component::RootDir | Component::Prefix(_) => return Err(RequestError::Absolute),
        }
    }

    let Some((leaf, parent_parts)) = components.split_last() else {
        return Err(RequestError::NotAFile);
    };
    if leaf.is_empty() {
        return Err(RequestError::NotAFile);
    }

    Ok(Request {
        parent: parent_parts.join("/"),
        leaf: leaf.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| (*item).to_owned()).collect()
    }

    #[test]
    fn strips_only_the_last_extension() {
        assert_eq!(short_name("example.test.rs"), "example.test");
        assert_eq!(short_name("prog/rust/error.rs"), "prog/rust/error");
        assert_eq!(short_name("notes"), "notes");
    }

    #[test]
    fn discovery_keeps_unique_names_short_and_disambiguates_duplicates() {
        let snippets = discover(&paths(&[
            "email/welcome.md",
            "prog/rust/cli.md",
            "prog/rust/cli.rs",
            "prog/rust/error.rs",
            "signature.txt",
        ]));

        let names: Vec<&str> = snippets
            .iter()
            .map(|snippet| snippet.name.as_str())
            .collect();
        assert_eq!(
            names,
            vec![
                "email/welcome",
                "prog/rust/cli.md",
                "prog/rust/cli.rs",
                "prog/rust/error",
                "signature",
            ]
        );
    }

    #[test]
    fn discovery_skips_hidden_paths_and_config() {
        let snippets = discover(&paths(&[
            "config.toml",
            ".hidden",
            ".secret/file.md",
            "visible.md",
            ".hidden_dir/file.md",
        ]));
        assert_eq!(
            snippets,
            vec![Snippet {
                name: "visible".to_owned(),
                path: "visible.md".to_owned(),
            }]
        );
    }

    #[test]
    fn exact_filenames_take_precedence_over_stripped_names() {
        let files = paths(&["notes", "notes.txt"]);
        assert_eq!(
            resolve_name("notes", &files),
            Lookup::Found("notes".to_owned())
        );
        assert_eq!(
            resolve_name("notes.txt", &files),
            Lookup::Found("notes.txt".to_owned())
        );
    }

    #[test]
    fn ambiguous_names_report_all_matches() {
        let files = paths(&["cli.md", "cli.rs"]);
        assert_eq!(
            resolve_name("cli", &files),
            Lookup::Ambiguous(paths(&["cli.md", "cli.rs"]))
        );
        assert_eq!(
            resolve_name("cli.md", &files),
            Lookup::Found("cli.md".to_owned())
        );
    }

    #[test]
    fn allows_dotted_short_names() {
        let files = paths(&["example.test.rs"]);
        assert_eq!(
            resolve_name("example.test", &files),
            Lookup::Found("example.test.rs".to_owned())
        );
    }

    #[test]
    fn parses_parent_and_leaf() {
        assert_eq!(
            parse_request("prog/rust/cli"),
            Ok(Request {
                parent: "prog/rust".to_owned(),
                leaf: "cli".to_owned(),
            })
        );
        assert_eq!(
            parse_request("signature"),
            Ok(Request {
                parent: String::new(),
                leaf: "signature".to_owned(),
            })
        );
    }

    #[test]
    fn rejects_unsafe_requests() {
        assert_eq!(parse_request(""), Err(RequestError::Empty));
        assert_eq!(parse_request("/etc/passwd"), Err(RequestError::Absolute));
        assert_eq!(
            parse_request("prog/../secret"),
            Err(RequestError::ParentTraversal)
        );
        assert_eq!(parse_request(".hidden/file"), Err(RequestError::Hidden));
    }
}
