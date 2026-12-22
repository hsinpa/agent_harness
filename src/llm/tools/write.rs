use std::fs;

use harness_macros::tool;

/// Write text to a file on disk. Creates the file if it doesn't exist, and replaces
/// everything in it if it does. The folder it goes in must already exist.
/// `path` can be absolute, or relative to the directory the harness runs in.
/// `content` is the full text of the file.
#[tool]
pub fn write(path: String, content: String) -> String {
    // `fs::write` creates (or empties) the file, writes all the text, and closes it.
    // On success it returns `Ok(())`: `()` means "nothing useful to give back".
    match fs::write(&path, &content) {
        // The model only knows what we tell it, so confirm that it worked.
        // `len()` on a String counts bytes, not characters.
        Ok(()) => format!("wrote {} bytes to {path}", content.len()),
        Err(e) => format!("error writing {path}: {e}"),
    }
}
