# Todify

Simple to-do app built with Rust and Iced. Organize tasks into lists with custom columns, sort them by card properties, save locally as JSON.

## Project Status

Project is under development. Code from old repository has been rebuilt.

## Authorship

This project was built with the help of an AI assistant, [Claude Code](https://claude.com/claude-code). It wrote the visual layer; the author wrote everything that makes the application work.

**Written by the author:**

- the core library: lists, columns, cards and saving to disk (`core/`);
- the application logic: state, messages, and when data is loaded and saved (`gui/src/app.rs`).

**Written by Claude Code**, from the author's specifications and with the author's review:

- the design mockups in Vue (`mockups/`);
- the colors, fonts and widget styles in Iced (`gui/src/style/`);
- the screens, widgets and dialogs in Iced (`gui/src/screens/`, `gui/src/widgets/`, `gui/src/overlays/`).

The author chose the color palettes and decided how each part should look and behave.

## Features

### Minimal Viable Product

- [x] Create, delete, and rename lists
- [x] Create, remove, and rename columns (e.g. backlog, in progress, etc.)
- [x] Create, delete, and rename cards in lists
- [x] Save and load lists from JSON file
- [x] Show lists in a sidebar and the selected list as a board
- [x] Move columns and cards by dragging them
- [x] Confirm before deleting a list, column, or card
- [x] Save with Ctrl+S and ask about unsaved changes on close
- [x] Show load and save errors in a dialog

### Full Release

- [x] Import and export lists to and from the user's desktop
- [x] Add, delete, and rename card properties (e.g. deadline date, priority, etc.)
- [x] Sort cards by their properties
- [x] Welcome screen
- [x] Settings screen and user preferences
- [x] Read-only mode and working with a corrupt lists file
- [x] Autosave after a period of inactivity
- [x] Single-instance lock
- [x] Warnings shown as toasts
- [x] Interface texts in one catalog, ready for other languages

## Requirements

- Rust 1.99 or newer

## Building

Clone the repository:

```bash
git clone https://github.com/naxemis/todify.git
cd todify
```

Build the workspace:

```bash
cargo build
```

## Running

Run the application with:

```bash
cargo run -p todify-gui
```

## Testing

Run all tests in this workspace:

```bash
cargo test --workspace --all-targets --all-features
```

Run tests with additional output:

```bash
cargo test --workspace -- --nocapture
```

## Development

Before opening a pull request, make sure that formatting, tests and Clippy checks pass.

To test it locally, run:

```bash
bash ./.scripts/check.rust.sh
```

To automatically format the code and apply available Clippy fixes, run:

```bash
bash ./.scripts/fix.rust.sh
```

## Contributing

1. Create a feature branch.
2. Implement the change and add or update tests.
3. Run the checks to verify formatting, linting and tests.
4. Update the documentation if the public behavior changes.
5. Open a pull request describing the change and how it was tested.