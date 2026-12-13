/**
 * The themes offered in the Settings screen. Dark Blue (the default colors in
 * `tokens.css`), Light and Graphite are real themes; the remaining one is a
 * placeholder that stands in for a theme added later.
 */

/**
 * Themes in display order.
 *
 * @type {ReadonlyArray<{ id: string, label: string }>}
 */
export const themes = Object.freeze([
  { id: 'dark-blue', label: 'Dark Blue' },
  { id: 'light', label: 'Light' },
  { id: 'graphite', label: 'Graphite' },
  { id: 'placeholder-3', label: 'Placeholder 3' },
]);
