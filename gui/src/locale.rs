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
}
