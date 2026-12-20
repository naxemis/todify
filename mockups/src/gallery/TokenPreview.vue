<!--
  Token preview, shown by the gallery under "Tokens": a swatch with the current
  value of every color token, the text sizes, and sample rows in the plain,
  hover, and selected state.
  The color list comes from the stylesheets: every `--color-*` property declared
  in a `:root` rule, in file order, so a new color in `tokens.css` cannot be
  left out. The names are collected once, during setup; the values are read on
  mount and again after every change of the `themeId` prop.
  Used to choose the colors and to map the tokens to Rust.
  The page layout uses the gallery chrome tokens. The page has no padding of its
  own, because the gallery already pads it. The sample window uses the app
  tokens, because it shows app elements.
  The "Contrast" section shows the WCAG contrast ratio of the hand-picked
  foreground/background pairs in `contrastPairs`; a pair with an alpha value is
  not measured. A theme can override the minimum ratios in `themeMinimums`.
  The danger button text is also measured on the panel and the selected row,
  because a dangerous ContextMenu item uses it there.
-->

<script setup>
import { computed, onMounted, ref, watch } from "vue";

const props = defineProps({
  themeId: { type: String, required: true },
});

/** Names of the `--color-*` properties of every `:root` rule, in file order. */
function readColorTokenNames() {
  const names = new Set();
  for (const sheet of document.styleSheets) {
    let rules;
    try {
      rules = sheet.cssRules;
    } catch {
      // A cross-origin sheet (e.g. from a browser extension) cannot be read.
      continue;
    }
    for (const rule of rules) {
      if (rule.selectorText !== ":root") {
        continue;
      }
      for (const name of rule.style) {
        if (name.startsWith("--color-")) {
          names.add(name);
        }
      }
    }
  }
  return [...names];
}

const colorTokens = readColorTokenNames();
if (colorTokens.length === 0) {
  console.error("No --color- tokens found in any :root rule");
}

const values = ref({});

function readValues() {
  const style = getComputedStyle(document.documentElement);
  const next = {};
  for (const name of colorTokens) {
    next[name] = style.getPropertyValue(name).trim();
  }
  values.value = next;
}

onMounted(readValues);

// The values depend on the `data-theme` attribute of <html>, which the gallery
// sets in its own watcher. `flush: 'post'` runs this one after that watcher and
// after the DOM update, so it never reads the colors of the previous theme.
watch(() => props.themeId, readValues, { flush: "post" });

// Default minimum ratios: 4.5 is WCAG AA for normal text, 3.0 is for UI
// elements that are not text. `themeMinimums` can override them per theme.
const contrastPairs = [
  { foreground: "--color-text", background: "--color-window", minimum: 4.5, kind: "text" },
  { foreground: "--color-text", background: "--color-panel", minimum: 4.5, kind: "text" },
  { foreground: "--color-text", background: "--color-card", minimum: 4.5, kind: "text" },
  { foreground: "--color-text", background: "--color-sidebar", minimum: 4.5, kind: "text" },
  { foreground: "--color-text", background: "--color-row-selected", minimum: 4.5, kind: "text" },
  { foreground: "--color-text-secondary", background: "--color-window", minimum: 4.5, kind: "text" },
  { foreground: "--color-text-secondary", background: "--color-panel", minimum: 4.5, kind: "text" },
  { foreground: "--color-text-secondary", background: "--color-card", minimum: 4.5, kind: "text" },
  { foreground: "--color-text-secondary", background: "--color-sidebar", minimum: 4.5, kind: "text" },
  { foreground: "--color-primary-button-text", background: "--color-primary-button", minimum: 4.5, kind: "text" },
  { foreground: "--color-primary-button-text", background: "--color-primary-button-hover", minimum: 4.5, kind: "text" },
  { foreground: "--color-danger-button-text", background: "--color-danger-button", minimum: 4.5, kind: "text" },
  { foreground: "--color-danger-button-text", background: "--color-panel", minimum: 4.5, kind: "text" },
  { foreground: "--color-danger-button-text", background: "--color-row-selected", minimum: 4.5, kind: "text" },
  { foreground: "--color-secondary-button-text", background: "--color-panel", minimum: 4.5, kind: "text" },
  { foreground: "--color-toast-title", background: "--color-panel", minimum: 4.5, kind: "text" },
  { foreground: "--color-read-only", background: "--color-window", minimum: 4.5, kind: "text" },
  { foreground: "--color-border", background: "--color-panel", minimum: 3.0, kind: "border" },
  { foreground: "--color-border", background: "--color-window", minimum: 3.0, kind: "border" },
];

// Stricter minimums by theme id and pair kind; a theme without an entry uses the
// minimums of `contrastPairs`. High Contrast is the accessibility theme: WCAG
// AAA (7.0) for text, and 4.5 for borders.
const themeMinimums = {
  "high-contrast": { text: 7.0, border: 4.5 },
};

const pairTokens = new Set(
  contrastPairs.flatMap((pair) => [pair.foreground, pair.background]),
);
for (const name of pairTokens) {
  if (!colorTokens.includes(name)) {
    console.error(`Contrast pair token ${name} not found in any :root rule`);
  }
}

/** `{ r, g, b, a }` of a `#rrggbb` or `rgba()` value, or null for anything else. */
function parseColor(value) {
  const hex = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(value);
  if (hex) {
    const [r, g, b] = hex.slice(1).map((channel) => parseInt(channel, 16));
    return { r, g, b, a: 1 };
  }
  const rgba = /^rgba\(\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d+)\s*,\s*(\d*\.?\d+)\s*\)$/.exec(value);
  if (rgba) {
    const [r, g, b, a] = rgba.slice(1).map(Number);
    return { r, g, b, a };
  }
  return null;
}

/** WCAG relative luminance of an opaque color. */
function relativeLuminance({ r, g, b }) {
  const [red, green, blue] = [r, g, b].map((channel) => {
    const c = channel / 255;
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/** WCAG contrast ratio of two opaque colors, from 1 to 21. */
function contrastRatio(first, second) {
  const a = relativeLuminance(first);
  const b = relativeLuminance(second);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

// Each unreadable value is reported once, not on every recomputation.
const reportedValues = new Set();

function readColor(name) {
  const value = values.value[name] ?? "";
  const color = parseColor(value);
  const key = `${name}: "${value}"`;
  if (!color && !reportedValues.has(key)) {
    reportedValues.add(key);
    console.error(`Cannot parse the color of ${key}`);
  }
  return color;
}

const contrastRows = computed(() => {
  // The first render happens before the values are read on mount.
  if (Object.keys(values.value).length === 0) {
    return [];
  }
  return contrastPairs.map((pair) => {
    const foreground = readColor(pair.foreground);
    const background = readColor(pair.background);
    if (!foreground || !background) {
      return { ...pair, result: "n/a", status: null };
    }
    if (foreground.a < 1 || background.a < 1) {
      return { ...pair, result: "n/a (alpha)", status: null };
    }
    const ratio = contrastRatio(foreground, background);
    const minimum = themeMinimums[props.themeId]?.[pair.kind] ?? pair.minimum;
    return {
      ...pair,
      result: `${ratio.toFixed(2)} / ${minimum.toFixed(1)}`,
      // Compared before rounding, so 4.496 is shown as 4.50 and still fails.
      status: ratio >= minimum ? "OK" : "FAIL",
    };
  });
});
</script>

<template>
  <div class="page">
    <section class="section">
      <h2 class="heading">Colors</h2>
      <div v-if="colorTokens.length > 0" class="swatch-list">
        <div v-for="name in colorTokens" :key="name" class="swatch-row">
          <div class="swatch" :style="{ background: `var(${name})` }"></div>
          <span>{{ name }}</span>
          <span class="secondary">{{ values[name] }}</span>
        </div>
      </div>
      <div v-else class="secondary">No color tokens found</div>
    </section>

    <section class="section">
      <h2 class="heading">Contrast</h2>
      <div class="contrast-list">
        <div
          v-for="row in contrastRows"
          :key="`${row.foreground} ${row.background}`"
          class="contrast-row"
        >
          <div
            class="contrast-sample"
            :style="{ background: `var(${row.background})` }"
          >
            <span v-if="row.kind === 'text'" :style="{ color: `var(${row.foreground})` }">Aa</span>
            <div
              v-else
              class="contrast-border"
              :style="{ borderColor: `var(${row.foreground})` }"
            ></div>
          </div>
          <span class="contrast-label">{{ row.foreground }} on {{ row.background }}</span>
          <span>{{ row.result }}</span>
          <span
            v-if="row.status"
            :class="row.status === 'OK' ? 'secondary' : 'fail'"
          >{{ row.status }}</span>
        </div>
      </div>
    </section>

    <section class="section">
      <h2 class="heading">Text sizes</h2>
      <div class="text-sample caption">--font-size-caption: Pack my box with five dozen jugs</div>
      <div class="text-sample body">--font-size-body: Pack my box with five dozen jugs</div>
      <div class="text-sample dialog-title">--font-size-dialog-title: Pack my box with five dozen jugs</div>
      <div class="text-sample screen-title">--font-size-screen-title: Pack my box with five dozen jugs</div>
    </section>

    <section class="section">
      <h2 class="heading">Window frame</h2>
      <div class="frame">
        <div class="sidebar">
          <div class="row">Plain row</div>
          <div class="row hoverable">Hover me</div>
          <div class="row selected">Selected row</div>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.page {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--gallery-section-gap);
}

.section {
  display: flex;
  flex-direction: column;
  gap: var(--gallery-section-header-gap);
}

.heading {
  margin: 0;
  font-size: var(--font-size-dialog-title);
  font-weight: var(--font-weight-semibold);
}

.secondary {
  color: var(--color-text-secondary);
}

/* Colors */
.swatch-list {
  display: flex;
  flex-direction: column;
  gap: var(--gallery-swatch-row-gap);
}

.swatch-row {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--gallery-swatch-gap);
}

.swatch {
  width: var(--gallery-swatch-size);
  height: var(--gallery-swatch-size);
  border: var(--border-width) solid var(--color-border);
}

/* Contrast */
.contrast-list {
  display: flex;
  flex-direction: column;
  gap: var(--gallery-swatch-row-gap);
}

.contrast-row {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--gallery-swatch-gap);
}

.contrast-sample {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  width: var(--gallery-contrast-sample-width);
  height: var(--gallery-swatch-size);
}

.contrast-border {
  box-sizing: border-box;
  width: calc(var(--gallery-swatch-size) - var(--gallery-swatch-gap) - var(--gallery-swatch-gap));
  height: calc(var(--gallery-swatch-size) - var(--gallery-swatch-gap) - var(--gallery-swatch-gap));
  border-style: solid;
  border-width: var(--border-width);
}

.contrast-label {
  flex-shrink: 0;
  width: var(--gallery-contrast-label-width);
}

.fail {
  color: var(--color-danger-button-text);
  font-weight: var(--font-weight-semibold);
}

/* Text sizes */
.caption {
  font-size: var(--font-size-caption);
}

.body {
  font-size: var(--font-size-body);
}

.dialog-title {
  font-size: var(--font-size-dialog-title);
  font-weight: var(--font-weight-semibold);
}

.screen-title {
  font-size: var(--font-size-screen-title);
  font-weight: var(--font-weight-semibold);
}

/* Window frame */
.frame {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--dialog-gap);
  width: var(--frame-width);
  height: var(--frame-height);
  padding: var(--window-padding);
  background: var(--color-window);
  /* Outline takes no layout space, so the inside stays exactly 640x480. */
  outline: var(--border-width) solid var(--color-border);
  overflow: auto;
}

.frame > * {
  flex-shrink: 0;
}

.sidebar {
  display: flex;
  flex-direction: column;
  gap: var(--sidebar-item-gap);
  width: var(--sidebar-width);
  padding: var(--sidebar-padding);
  background: var(--color-sidebar);
}

.row {
  display: flex;
  align-items: center;
  height: var(--row-height);
  padding: 0 var(--row-padding-x);
  border-radius: var(--row-radius);
}

.hoverable:hover {
  background: var(--color-row-hover);
}

.selected {
  background: var(--color-row-selected);
}
</style>
