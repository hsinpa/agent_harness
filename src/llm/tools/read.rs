use std::fs;

use harness_macros::tool;

/// The most lines one call may return, whatever the model asks for,
/// so that one big file can't fill the whole context window.
const LINE_LIMIT: usize = 200;

/// Read part of a text file from disk. Returns at most 200 lines per call.
/// `path` can be absolute, or relative to the directory the harness runs in.
/// `start_line` is the first line to return, counting from 1.
/// `max_lines` is how many lines to return, up to 200.
/// If the file has other lines, a note at the end says which lines you got and how many there are.
#[tool]
pub fn read(path: String, start_line: usize, max_lines: usize) -> String {
    // `read_to_string` opens the file, reads all of it as UTF-8 text, and closes it.
    // It returns a Result: Ok(contents) or Err(why it failed).
    let contents = match fs::read_to_string(&path) {
        Ok(contents) => contents,
        // Return the error as text instead of crashing, so the model can
        // see what went wrong (e.g. "file not found") and try another path.
        Err(e) => return format!("error reading {path}: {e}"),
    };

    // `split_inclusive` keeps the newline at the end of each line, so the text stays exact.
    let lines: Vec<&str> = contents.split_inclusive('\n').collect();
    let total = lines.len();

    // The model counts from 1, Rust from 0. `saturating_sub` stops at 0 instead of
    // overflowing, in case the model sends 0.
    let start = start_line.saturating_sub(1);
    if start > 0 && start >= total {
        return format!("error: {path} has only {total} lines");
    }

    // `clamp` keeps the number between 1 and the limit; `min` stops at the end of the file.
    let end = (start + max_lines.clamp(1, LINE_LIMIT)).min(total);
    // `[start..end]` is a slice: a view of those lines, without copying them.
    let text = lines[start..end].concat();

    if start == 0 && end == total {
        return text; // the whole file, so no note is needed
    }
    format!("{text}\n[lines {}-{end} of {total}]", start + 1)
}
