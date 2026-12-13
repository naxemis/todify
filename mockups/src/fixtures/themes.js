/**
 * The themes offered in the Settings screen. Dark Blue is the default (the
 * `:root` colors in `tokens.css`); every other theme has its own
 * `[data-theme="<id>"]` block there.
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
  { id: 'high-contrast', label: 'High Contrast' },
]);
