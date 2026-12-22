use std::fs;

use harness_macros::tool;

/// List the files and folders inside a directory. Folders end with `/`.
/// `path` can be absolute, or relative to the directory the harness runs in (use "." for it).
#[tool]
pub fn list(path: String) -> String {
    // `read_dir` gives an iterator over the directory's entries, or Err if it can't open it.
    let entries = match fs::read_dir(&path) {
        Ok(entries) => entries,
        Err(e) => return format!("error listing {path}: {e}"),
    };

    let mut names = Vec::new();
    // Each entry is itself a Result: reading one entry can fail on its own.
    // `.flatten()` keeps the Ok ones and skips the errors.
    for entry in entries.flatten() {
        let mut name = entry.file_name().to_string_lossy().to_string();
        if entry.path().is_dir() {
            name.push('/');
        }
        names.push(name);
    }
    names.sort();
    names.join("\n")
}
