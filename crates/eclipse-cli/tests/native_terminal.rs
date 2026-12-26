//! The full-screen interface leaves the pointer, the selection and the clipboard to the terminal.
//!
//! This is a rule about what must *not* be in the code, so it is checked against the source text
//! rather than against behaviour: a mouse handler is invisible to a test until the day one comes
//! back, and the day it comes back is the day the terminal stops owning its own selection, its own
//! right-click menu and its own copy — which is the bug this file exists to keep away. The names
//! below are the identifiers the layer was made of, not prose, so a comment may still explain the
//! choice.
//!
//! It lives here rather than in `tui`'s own tests because a guard written in the file it scans
//! would find itself: the words it forbids are the words it carries.

/// Mouse reporting and the clipboard layer, by the names only code would use for them. Prose is
/// deliberately not matched: the files below explain the choice, and an explanation of the thing
/// forbidden is not the thing.
const FORBIDDEN: [&str; 13] = [
    "EnableMouseCapture",
    "DisableMouseCapture",
    "PushMouseReport",
    "PopMouseReport",
    "MouseEvent",
    "MouseButton",
    "MouseEventKind",
    "clipboard::",
    "clipboard_path",
    "osc52",
    "wl-copy",
    "xclip",
    "xsel",
];

#[test]
fn the_interface_never_asks_for_the_pointer_or_touches_a_clipboard() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tui");
    // `#2363`: every `.rs` file in the directory, not a list of three — a fourth submodule (input,
    // events, clipboard) is exactly where this layer would come back, and a hardcoded list would
    // never look at it.
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|why| panic!("could not list {}: {why}", dir.display()))
        .map(|entry| entry.expect("a directory entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.sort();
    assert!(
        !files.is_empty(),
        "no Rust sources under {}: the directory moved, or this guard reads nothing",
        dir.display()
    );
    for path in files {
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|why| panic!("could not read {}: {why}", path.display()));
        // `#2664`: the scan reads the source *without its comments*. This file's own `//!` and the
        // doc comment on `FORBIDDEN` promise that prose explaining the choice is not the thing
        // forbidden — and a `//` comment naming `osc52` to say why it is not used is that promise
        // being kept, not broken. Matching raw text made both doc comments false.
        let code = without_comments(&text);
        for forbidden in FORBIDDEN {
            assert!(
                !code.contains(forbidden),
                "{} still mentions {forbidden:?}: the terminal owns the selection, its own menu \
                 and its own clipboard, and asking for any of them takes them back",
                path.display()
            );
        }
    }
}

/// The source with every comment removed, so the scan reads code and nothing else (`#2664`).
///
/// Line comments run to the end of the line. Block comments nest in Rust, and an unbalanced `/*`
/// would otherwise eat the rest of the file and make the guard pass by accident, so the depth is
/// counted. String literals are left alone — a name inside one is still the name.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find('/') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        if let Some(after) = tail.strip_prefix("//") {
            // A line comment: drop to the newline, keep the newline itself.
            let end = after.find('\n').map(|i| i + 1).unwrap_or(after.len());
            rest = &after[end..];
        } else if tail.starts_with("/*") {
            let mut depth = 0usize;
            let mut i = 0usize;
            let bytes = tail.as_bytes();
            while i + 1 < bytes.len() {
                if bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
            rest = &tail[i..];
        } else {
            // A lone `/`, which is division or part of a path: keep it and carry on past it.
            out.push('/');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}
