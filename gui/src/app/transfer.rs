// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The file dialogs of the system for moving lists to and from a file, and the
//! file name that the save dialog suggests.

use std::path::PathBuf;

use iced::{Task, window};

/// The name that the save dialog suggests for the export of all lists.
pub(super) const ALL_LISTS_FILE_NAME: &str = "todify-lists.json";

/// How much of the name of a list goes into a file name, in characters.
const MAX_LIST_NAME_CHARS: usize = 100;

/// Asks the user where to save a JSON file, with `file_name` suggested. The
/// dialog has the Todify window as its parent. Gives `None` when the user
/// cancels and when there is no window.
///
/// The path is given as the dialog returns it, also without an extension. A
/// corrected path could name another file, which the dialog never asked about,
/// and the export would replace it without a word.
pub(super) fn save_dialog(file_name: String) -> Task<Option<PathBuf>> {
    json_dialog(move |dialog| dialog.set_file_name(&file_name).save_file())
}

/// Asks the user which JSON file to open, one only. The dialog has the Todify
/// window as its parent. Gives `None` when the user cancels and when there is
/// no window.
pub(super) fn open_dialog() -> Task<Option<PathBuf>> {
    json_dialog(rfd::AsyncFileDialog::pick_file)
}

/// Opens a file dialog for JSON files with the Todify window as its parent.
/// `show` finishes the dialog and opens it, which decides what it asks for.
fn json_dialog<F>(
    show: impl Fn(rfd::AsyncFileDialog) -> F + Clone + Send + 'static,
) -> Task<Option<PathBuf>>
where
    F: Future<Output = Option<rfd::FileHandle>> + Send + 'static,
{
    window::oldest().then(move |window_id| {
        let Some(window_id) = window_id else {
            return Task::done(None);
        };
        // A copy, because `then` may call this closure more than once.
        let show = show.clone();

        // The window lends its handle only inside `run`, so the dialog is built
        // there. What comes out is a future, which the next step waits for.
        window::run(window_id, move |parent| {
            let dialog = rfd::AsyncFileDialog::new()
                .add_filter("JSON", &["json"])
                .set_parent(parent);

            show(dialog)
        })
        .then(Task::future)
        .map(|file| file.map(|file| file.path().to_path_buf()))
    })
}

/// The file name that the save dialog suggests for the export of the list
/// `list_name`: the name with `.json`, changed where a file system would not
/// take it. Windows has the strictest rules, so they apply on every system.
pub(super) fn list_file_name(list_name: &str) -> String {
    let cut: String = list_name
        .chars()
        .map(|character| {
            if is_forbidden_in_file_name(character) {
                '_'
            } else {
                character
            }
        })
        .take(MAX_LIST_NAME_CHARS)
        .collect();
    // After the cut, which can leave a dot or a space at the end.
    let stem = cut.trim_end_matches(['.', ' ']);
    let stem = if stem.is_empty() { "list" } else { stem };

    // Windows reserves a device name also with anything after a dot, so the `_`
    // goes right after the name, not at the end.
    let (first, rest) = stem.split_at(stem.find('.').unwrap_or(stem.len()));

    if is_device_name(first) {
        format!("{first}_{rest}.json")
    } else {
        format!("{stem}.json")
    }
}

/// Whether Windows allows no file name with `character` in it.
fn is_forbidden_in_file_name(character: char) -> bool {
    matches!(
        character,
        '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
    ) || character.is_control()
}

/// Whether Windows reserves `name` for a device, in any letter case.
fn is_device_name(name: &str) -> bool {
    // Windows ignores the spaces before the dot.
    let name = name.trim_end_matches(' ').to_ascii_uppercase();

    match name.as_str() {
        "CON" | "PRN" | "AUX" | "NUL" => true,
        _ => name
            .strip_prefix("COM")
            .or_else(|| name.strip_prefix("LPT"))
            .is_some_and(|number| matches!(number.as_bytes(), [b'1'..=b'9'])),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_name_becomes_a_file_name_that_windows_takes() {
        let cases = [
            ("Shopping", "Shopping.json"),
            ("Zażółć gęślą jaźń", "Zażółć gęślą jaźń.json"),
            ("v1.2 plan", "v1.2 plan.json"),
            (r#"a<b>c:d"e/f\g|h?i*j"#, "a_b_c_d_e_f_g_h_i_j.json"),
            ("a\tb\nc\u{7f}", "a_b_c_.json"),
            ("Done. . ", "Done.json"),
            ("...", "list.json"),
            ("", "list.json"),
            ("<>:", "___.json"),
            ("CON", "CON_.json"),
            ("prn", "prn_.json"),
            ("Aux", "Aux_.json"),
            ("NUL.", "NUL_.json"),
            ("con.txt", "con_.txt.json"),
            ("Com1 .old", "Com1 _.old.json"),
            ("LPT9", "LPT9_.json"),
            ("COM0", "COM0.json"),
            ("COM10", "COM10.json"),
            ("Console", "Console.json"),
            ("my.con", "my.con.json"),
        ];

        for (list_name, file_name) in cases {
            assert_eq!(list_file_name(list_name), file_name, "{list_name:?}");
        }
    }

    #[test]
    fn a_long_name_is_cut_by_characters() {
        // Two bytes each, so a cut by bytes would give another length.
        let file_name = list_file_name(&"ż".repeat(150));

        assert_eq!(file_name, format!("{}.json", "ż".repeat(100)));
    }

    #[test]
    fn a_dot_that_the_cut_leaves_at_the_end_is_removed() {
        let start = "a".repeat(99);

        let file_name = list_file_name(&format!("{start}. and more"));

        assert_eq!(file_name, format!("{start}.json"));
    }
}
