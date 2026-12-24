// Copyright (c) 2026 naxemis
// AGPL 3.0

//! The catalog of the texts the GUI shows, read from `gui/locales/en.json`.
//! Each section of the file is a struct and each text is a field, so a mistyped
//! key does not compile and a text nothing reads is reported as dead code. A
//! key missing from the file or unknown to the structs fails the tests.

use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Catalog {
    pub(crate) app_name: String,
    pub(crate) window: Window,
    pub(crate) welcome: Welcome,
    pub(crate) home: Home,
    pub(crate) list: ListScreen,
    pub(crate) settings: Settings,
    pub(crate) sidebar: Sidebar,
    pub(crate) table: Table,
    /// The state that a screen header names in read-only mode. The button that
    /// leads there is `actions.read_only`.
    pub(crate) read_only_label: String,
    pub(crate) themes: ThemeLabels,
    pub(crate) error_details: ErrorDetails,
    pub(crate) errors: Errors,
    pub(crate) warnings: Warnings,
    pub(crate) unsaved_changes: UnsavedChanges,
    pub(crate) confirm: Confirm,
    pub(crate) import_conflict: ImportConflict,
    pub(crate) list_name: NameDialog,
    pub(crate) column_name: NameDialog,
    pub(crate) card_form: CardDialog,
    pub(crate) property_form: PropertyDialog,
    pub(crate) properties: PropertiesDialog,
    pub(crate) sort_form: SortDialog,
    pub(crate) property: PropertyTexts,
    pub(crate) details: Details,
    pub(crate) actions: Actions,
}

/// The titles of the window that tell the save status.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Window {
    pub(crate) saving: String,
    pub(crate) unsaved: String,
}

/// The texts of the Welcome screen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Welcome {
    pub(crate) tagline: String,
    pub(crate) loading: String,
    pub(crate) open_lists: String,
}

/// The texts of the Home screen.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Home {
    pub(crate) title: String,
    pub(crate) import: String,
    pub(crate) export_all: String,
    pub(crate) new_list: String,
    pub(crate) hint: String,
    pub(crate) options_hint: String,
    pub(crate) empty: String,
    pub(crate) create_first_list: String,
    pub(crate) summary: Summary,
}

/// The counts of all lists, columns and cards, with `separator` between them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Summary {
    pub(crate) lists: Plural,
    pub(crate) columns: Plural,
    pub(crate) cards: Plural,
    pub(crate) separator: String,
}

/// The texts of the List screen. The sort button has one label for each state of
/// the sorting.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListScreen {
    pub(crate) sort: String,
    pub(crate) sorted_ascending: String,
    pub(crate) sorted_descending: String,
    pub(crate) properties: String,
    pub(crate) empty: String,
}

/// The texts of the Settings screen. `version` is a template for `fill`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Settings {
    pub(crate) title: String,
    pub(crate) back: String,
    pub(crate) theme: String,
    pub(crate) data_file: String,
    pub(crate) about: String,
    pub(crate) version: String,
}

/// The texts of the sidebar.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sidebar {
    pub(crate) home: String,
    pub(crate) settings: String,
    pub(crate) empty: String,
}

/// The texts of the board of a list.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Table {
    pub(crate) add_card: String,
    pub(crate) add_column: String,
}

/// The names of the themes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ThemeLabels {
    pub(crate) dark_blue: String,
    pub(crate) light: String,
    pub(crate) graphite: String,
    pub(crate) high_contrast: String,
}

/// The technical details behind "More details" of an error dialog or a toast.
/// They are templates for `fill`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ErrorDetails {
    pub(crate) path_and_source: String,
    pub(crate) data_directory_not_found: String,
    pub(crate) unsupported_format_version: String,
    pub(crate) locked_by_another_instance: String,
    pub(crate) inside_data_directory: String,
    pub(crate) no_lists: String,
    pub(crate) inconsistent_lists: String,
    pub(crate) list_id_limit_reached: String,
}

/// A title and the message under it, in a dialog or a toast.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Notice {
    pub(crate) title: String,
    pub(crate) message: String,
}

/// The texts of the error dialogs.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Errors {
    pub(crate) data_folder_unavailable: Notice,
    pub(crate) locked_by_another_instance: Notice,
    pub(crate) lists_save_failed: Notice,
    pub(crate) lists_load_failed: ListsLoadFailed,
    pub(crate) lists_export_failed: Notice,
    pub(crate) lists_import_failed: Notice,
}

/// The texts of the dialog of a failed load. Its message depends on whether the
/// dialog offers "Work anyway".
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListsLoadFailed {
    pub(crate) title: String,
    pub(crate) message: String,
    pub(crate) message_with_work_anyway: String,
}

/// The texts of the toasts.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Warnings {
    pub(crate) lists_recovered: ListsRecovered,
    pub(crate) startup_snapshot_failed: Notice,
    pub(crate) directory_sync_failed: Notice,
    pub(crate) lists_refresh_failed: Notice,
    pub(crate) autosave_failed: Notice,
    pub(crate) preferences_save_failed: Notice,
    pub(crate) preferences_load_failed: Notice,
}

/// The texts of the toast about recovered lists. `message_with_path` is a
/// template for `fill`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ListsRecovered {
    pub(crate) title: String,
    pub(crate) message: String,
    pub(crate) message_with_path: String,
}

/// The texts of the dialog that asks what to do with unsaved changes.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct UnsavedChanges {
    pub(crate) not_saved: Notice,
    pub(crate) save_failed: Notice,
}

/// The questions of the dialog that confirms a deletion. The messages that name
/// what is deleted are templates for `fill`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Confirm {
    pub(crate) delete_list: Notice,
    pub(crate) delete_column: Notice,
    pub(crate) delete_card: Notice,
    pub(crate) delete_property: Notice,
    pub(crate) delete_options: DeleteOptions,
}

/// The question about deleted options. Its message counts the cards that use
/// them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DeleteOptions {
    pub(crate) title: String,
    pub(crate) message: Plural,
}

/// A text about a number of things, with `{count}` for the number. It has the
/// two forms of English; languages such as Polish need more.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Plural {
    pub(crate) one: String,
    pub(crate) other: String,
}

impl Plural {
    /// The form for `count`, with `count` as its `{count}`. Only 1 takes `one`.
    pub(crate) fn with_count(&self, count: usize) -> String {
        let template = if count == 1 { &self.one } else { &self.other };

        fill(template, &[("count", &count.to_string())])
    }
}

/// The texts of the dialog about imported names that are already in use. The
/// messages are templates for `fill`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ImportConflict {
    pub(crate) one_name: Notice,
    pub(crate) more_names: Notice,
}

/// The texts of a dialog that names a new list or column, or renames one.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NameDialog {
    pub(crate) create_title: String,
    pub(crate) rename_title: String,
    pub(crate) placeholder: String,
}

/// The texts of the dialog that creates a card or edits one. The names of the
/// property fields come from the list.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CardDialog {
    pub(crate) create_title: String,
    pub(crate) edit_title: String,
    pub(crate) name_placeholder: String,
    pub(crate) description_placeholder: String,
    pub(crate) date_placeholder: String,
}

/// The texts of the dialog that creates a property or edits one.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PropertyDialog {
    pub(crate) create_title: String,
    pub(crate) edit_title: String,
    pub(crate) name_placeholder: String,
    pub(crate) option_placeholder: String,
    pub(crate) type_label: String,
    pub(crate) add_option: String,
}

/// The texts of the dialog with the properties of a list.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PropertiesDialog {
    pub(crate) title: String,
    pub(crate) empty: String,
    pub(crate) add_property: String,
}

/// The texts of the dialog that sorts the cards.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SortDialog {
    pub(crate) title: String,
    pub(crate) property_label: String,
    pub(crate) direction_label: String,
}

/// The words for card properties that more than one place can use.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PropertyTexts {
    pub(crate) kinds: KindLabels,
    pub(crate) priorities: PriorityLabels,
    pub(crate) directions: DirectionLabels,
    /// What a card shows for a checked box.
    pub(crate) yes: String,
    /// The label of the entry that chooses nothing: a card without a value, or
    /// a list without a sorting.
    pub(crate) none: String,
    pub(crate) no_options: String,
    pub(crate) empty_option_name: String,
    pub(crate) invalid_number: String,
    pub(crate) invalid_date: String,
}

/// The names of the property types.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct KindLabels {
    pub(crate) text: String,
    pub(crate) number: String,
    pub(crate) date: String,
    pub(crate) priority: String,
    pub(crate) checkbox: String,
    pub(crate) choice: String,
}

/// The names of the priorities.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PriorityLabels {
    pub(crate) low: String,
    pub(crate) medium: String,
    pub(crate) high: String,
}

/// The names of the sort directions.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DirectionLabels {
    pub(crate) ascending: String,
    pub(crate) descending: String,
}

/// The labels of the switch that shows or hides a technical detail.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Details {
    pub(crate) more: String,
    pub(crate) hide: String,
}

/// The labels of the buttons and menu items that more than one place can use.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Actions {
    pub(crate) quit: String,
    pub(crate) retry: String,
    pub(crate) dismiss: String,
    pub(crate) read_only: String,
    pub(crate) work_anyway: String,
    pub(crate) cancel: String,
    pub(crate) save_and_close: String,
    pub(crate) create: String,
    pub(crate) save: String,
    pub(crate) rename: String,
    pub(crate) edit: String,
    pub(crate) close: String,
    pub(crate) apply: String,
    pub(crate) delete: String,
    pub(crate) export: String,
    pub(crate) replace: String,
    pub(crate) keep_both: String,
}

const ENGLISH: &str = include_str!("../locales/en.json");

/// The catalog, parsed on the first call. A second language is a new file in
/// `gui/locales/` and a choice of the catalog here.
pub(crate) fn texts() -> &'static Catalog {
    static CATALOG: LazyLock<Catalog> = LazyLock::new(|| {
        // The file is a part of the program and a test parses it.
        serde_json::from_str(ENGLISH).expect("the bundled catalog is valid")
    });

    &CATALOG
}

/// `template` with each `{name}` replaced by the value that `values` pairs with
/// `name`. The template is read once, so braces in a value stay as they are. An
/// unknown name and a brace that is not closed stay in the text.
pub(crate) fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut filled = String::with_capacity(template.len());
    let mut rest = template;

    while let Some(open) = rest.find('{') {
        filled.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let placeholder = after.split_once('}').and_then(|(name, tail)| {
            let (_, value) = values.iter().find(|(key, _)| *key == name)?;

            Some((value, tail))
        });

        match placeholder {
            Some((value, tail)) => {
                filled.push_str(value);
                rest = tail;
            }
            // Only the brace is taken, so a placeholder right after it is
            // still found.
            None => {
                filled.push('{');
                rest = after;
            }
        }
    }

    filled.push_str(rest);
    filled
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn bundled() -> Value {
        serde_json::from_str(ENGLISH).unwrap()
    }

    fn assert_no_empty_text(path: &str, value: &Value) {
        match value {
            Value::String(text) => assert!(!text.trim().is_empty(), "{path} is empty"),
            Value::Object(section) => {
                for (key, value) in section {
                    assert_no_empty_text(&format!("{path}.{key}"), value);
                }
            }
            _ => panic!("{path} is neither a text nor a section"),
        }
    }

    #[test]
    fn the_bundled_catalog_parses() {
        assert_eq!(texts().app_name, "Todify");
    }

    #[test]
    fn no_text_is_empty() {
        assert_no_empty_text("catalog", &bundled());
    }

    #[test]
    fn an_unknown_key_is_an_error() {
        let mut catalog = bundled();
        catalog["welcome"]["unknown"] = json!("text");

        assert!(serde_json::from_value::<Catalog>(catalog).is_err());
    }

    #[test]
    fn a_missing_key_is_an_error() {
        let mut catalog = bundled();
        catalog["welcome"]
            .as_object_mut()
            .unwrap()
            .remove("tagline");

        assert!(serde_json::from_value::<Catalog>(catalog).is_err());
    }

    #[test]
    fn a_plural_takes_the_form_for_the_count() {
        let cards = Plural {
            one: "{count} card".to_owned(),
            other: "{count} cards".to_owned(),
        };

        assert_eq!(cards.with_count(0), "0 cards");
        assert_eq!(cards.with_count(1), "1 card");
        assert_eq!(cards.with_count(2), "2 cards");
    }

    #[test]
    fn fill_replaces_every_placeholder() {
        let filled = fill("{a} and {b}, then {a}", &[("a", "one"), ("b", "two")]);

        assert_eq!(filled, "one and two, then one");
    }

    #[test]
    fn fill_does_not_search_an_inserted_value() {
        let values = [("path", "{source}.json"), ("source", "denied")];

        assert_eq!(fill("{path}: {source}", &values), "{source}.json: denied");
    }

    #[test]
    fn fill_keeps_an_unknown_placeholder() {
        let filled = fill("{unknown}: {a}", &[("a", "one")]);

        assert_eq!(filled, "{unknown}: one");
    }

    #[test]
    fn fill_keeps_a_brace_that_is_not_closed() {
        assert_eq!(fill("{a} and {a", &[("a", "one")]), "one and {a");
        assert_eq!(fill("{ and {a}", &[("a", "one")]), "{ and one");
    }

    #[test]
    fn fill_keeps_a_text_without_placeholders() {
        assert_eq!(fill("No fields }", &[("a", "one")]), "No fields }");
        assert_eq!(fill("", &[]), "");
    }

    #[test]
    fn fill_handles_text_outside_ascii() {
        let filled = fill("Zażółć {name}…", &[("name", "gęślą jaźń")]);

        assert_eq!(filled, "Zażółć gęślą jaźń…");
    }
}
