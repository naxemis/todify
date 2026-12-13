# Todify Mockups

Visual mockups of the Todify GUI built with Vue. They are the reference for colors, fonts, and spacing implemented in `gui/` with Iced.

## Rules

- Use only what Iced can reproduce: background, border (width, radius, color), container shadow, padding, spacing, row/column layout, one font family, text sizes.
- No animations, transitions, hover effects beyond a color change, CSS grid, or blur.
- Components contain no literal values; everything comes from `src/tokens.css`.
- The window frame is 640×480, matching `window_size` in `gui/src/main.rs`.

## TODO

- [x] Project setup
  - [x] Scaffold Vite + Vue in `mockups/` (no router, no store, no tests)
  - [x] Confirm `npm run dev` serves the starter page
  - [x] Remove starter components and assets
  - [x] Confirm `mockups/.gitignore` covers `node_modules/` and `dist/`
- [x] Design tokens
  - [x] Spacing scales
  - [x] Corner radius
  - [x] Text sizes and font family
  - [x] Color set with a dropdown list
  - [x] Name every token so it maps one-to-one to a Rust constant
- [x] Fixtures
  - [x] Fake lists and items shaped like the `core` model
  - [x] Edge cases: no lists, empty list, very long name, enough items to scroll
- [x] Widgets
  - [x] Sidebar: lists, selected list, select and delete events
  - [x] Table: items of the selected list, stateless
- [x] Overlays
  - [x] Shared button widget
  - [x] Dialog frame: title, body slot, button row; emits only the chosen button
  - [x] Confirm dialog built on the dialog frame
  - [x] Error dialog with caller-given buttons
  - [x] Toast
- [x] Screens
  - [x] Welcome
  - [x] Home
  - [x] List: sidebar, table, empty state when nothing is selected
  - [x] Settings
- [x] Scene gallery
  - [x] Scene list on the left, 640×480 frame on the right
  - [x] Scene record: screen, screen state, optional overlay
  - [x] Overlays render in a layer above the screen, inside the frame
  - [x] Selected scene stored in the URL hash
  - [x] Global theme switch (themes from `fixtures/themes.js`)
  - [x] Token preview as a gallery entry (`#tokens`)
  - [x] Scenes: welcome; home with and without lists; list selected, unselected, and empty; list with delete confirmation; welcome with load error (read-only, work anyway, retry); list with save error; list with warning toast; read-only mode (if it looks different); settings
- [x] Visual pass
  - [x] Set colors, fonts, and final spacing in `src/tokens.css` only
  - [x] Check every scene in every theme
  - [x] Extend the scale instead of adding one-off values
  - [x] Confirm no color or `px` literals exist outside `src/tokens.css` (`npm run check:tokens`)
- [ ] Handoff to Iced
  - [x] Map every token to a constant in the `gui` style module
  - [ ] Map every component style (button, dialog container, table row) to an Iced style function
  - [ ] Simplify anything that does not translate back in the mockups
- [ ] Docker
  - [ ] Decide what the container serves: Vite dev server with mounted sources, or a static build
  - [ ] `Dockerfile` in `mockups/`
  - [ ] `.dockerignore` excluding `node_modules/` and `dist/`
  - [ ] Dev server variant: listen on all interfaces, expose the port, mount `src/`
  - [ ] Static variant: multi-stage build, serve `dist/` from a small web server image
  - [ ] Document build and run commands in `mockups/README.md`
  - [ ] Confirm the gallery opens from the host and, for the dev variant, reloads on edit
