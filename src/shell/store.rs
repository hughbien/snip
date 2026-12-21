use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use snip_core::config::{self, Config};
use snip_core::name::{Snippet, discover, is_snippet_path};

pub fn snippet_root() -> Result<PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or_else(|| "cannot find home directory".to_owned())?;
    Ok(PathBuf::from(home).join(".snip"))
}

pub fn load_config(root: &Path) -> Result<Config, String> {
    let path = root.join("config.toml");
    match fs::read_to_string(&path) {
        Ok(source) => config::parse(&source),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(error) => Err(format!("cannot read {}: {error}", path.display())),
    }
}

pub fn list_snippets(root: &Path) -> Result<Vec<Snippet>, String> {
    let mut paths = Vec::new();
    match walk(root, "", &mut paths) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => {
            return Err(format!(
                "cannot read snippets in {}: {error}",
                root.display()
            ));
        }
    }
    paths.sort();
    Ok(discover(&paths))
}

pub fn list_directory(root: &Path, parent: &str) -> Result<Vec<String>, String> {
    let directory = if parent.is_empty() {
        root.to_path_buf()
    } else {
        root.join(parent)
    };

    let read_dir = match fs::read_dir(&directory) {
        Ok(read_dir) => read_dir,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(format!(
                "cannot read snippets in {}: {error}",
                directory.display()
            ));
        }
    };

    if !is_within_root(root, &directory) {
        return Err("snippet path escapes the snippets directory".to_owned());
    }

    let mut filenames = Vec::new();
    for entry in read_dir {
        let entry = entry
            .map_err(|error| format!("cannot read snippets in {}: {error}", directory.display()))?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }

        let relative = join_relative(parent, name);
        if !is_snippet_path(&relative) {
            continue;
        }

        let file_type = entry.file_type().map_err(|error| {
            format!("cannot inspect snippet {}: {error}", entry.path().display())
        })?;
        if file_type.is_file() {
            filenames.push(name.to_owned());
        }
    }

    filenames.sort();
    Ok(filenames)
}

pub fn read_snippet(root: &Path, relative: &str) -> Result<Vec<u8>, String> {
    let path = root.join(relative);
    let bytes = fs::read(&path).map_err(|error| {
        format!(
            "cannot read snippet '{}' at {}: {error}",
            relative,
            path.display()
        )
    })?;
    std::str::from_utf8(&bytes).map_err(|_| format!("snippet '{relative}' is not valid UTF-8"))?;
    Ok(bytes)
}

fn walk(directory: &Path, prefix: &str, paths: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_name = entry.file_name();
        let Some(name) = file_name.to_str() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }

        let relative = join_relative(prefix, name);
        if relative == "config.toml" {
            continue;
        }

        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            walk(&entry.path(), &relative, paths)?;
        } else if file_type.is_file() && is_snippet_path(&relative) {
            paths.push(relative);
        }
    }
    Ok(())
}

fn join_relative(parent: &str, name: &str) -> String {
    if parent.is_empty() {
        name.to_owned()
    } else {
        format!("{parent}/{name}")
    }
}

fn is_within_root(root: &Path, directory: &Path) -> bool {
    let (Ok(root), Ok(directory)) = (fs::canonicalize(root), fs::canonicalize(directory)) else {
        return true;
    };
    directory.starts_with(root)
}
