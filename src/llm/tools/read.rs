use std::fs;

use harness_macros::tool;

/// Read a text file from disk and return its contents.
/// `path` can be absolute, or relative to the directory the harness runs in.
#[tool]
pub fn read(path: String) -> String {
    // `read_to_string` opens the file, reads all of it as UTF-8 text, and closes it.
    // It returns a Result: Ok(contents) or Err(why it failed).
    match fs::read_to_string(&path) {
        Ok(contents) => contents,
        // Return the error as text instead of crashing, so the model can
        // see what went wrong (e.g. "file not found") and try another path.
        Err(e) => format!("error reading {path}: {e}"),
    }
}
