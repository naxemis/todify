# Todify

Simple to-do app built with Rust and Iced. Organize tasks into lists with custom columns, sort them by card properties, save locally as JSON.

## Project Status

Project is under development. Code from old repository has been rebuilt.

## Authorship

The application logic (`core/` and the application code in `gui/`) is written by the author.

The color palettes and how each part should look and behave were specified by the author. [Claude Code](https://claude.com/claude-code) implemented them from those specifications, with the author's review:

- `mockups/`: the Vue design mockups, including the design tokens, themes and components;
- `gui/src/style/`: the translation of the mockup tokens into Iced constants and style functions.

## Features

### Minimal Viable Product

- [x] Create, delete, and rename lists
- [x] Create, remove, and rename columns (e.g. backlog, in progress, etc.)
- [x] Create, delete, and rename cards in lists
- [x] Move cards between columns
- [x] Save and load lists from JSON file
- [ ] GUI using Iced

### Full Release

- [ ] Import and export lists to and from the user's desktop
- [ ] Add, delete, and rename card properties (e.g. deadline date, priority, etc.)
- [ ] Sort cards by their properties
- [ ] Welcome screen
- [ ] Settings screen and user preferences
- [ ] Read-only mode and working with a corrupt lists file
- [ ] Autosave after a period of inactivity
- [ ] Single-instance lock
- [ ] Warnings shown as toasts
- [ ] Localized error messages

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
bash ./.github/scripts/check.sh
```

To automatically format the code and apply available Clippy fixes, run:

```bash
bash ./.github/scripts/fix.sh
```

## Contributing

1. Create a feature branch.
2. Implement the change and add or update tests.
3. Run the checks to verify formatting, linting and tests.
4. Update the documentation if the public behavior changes.
5. Open a pull request describing the change and how it was tested.