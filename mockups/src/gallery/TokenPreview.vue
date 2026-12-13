<!--
  Token preview, shown by the gallery under "Tokens": a swatch with the current
  value of every color token, the text sizes, and sample rows in the plain,
  hover, and selected state.
  The color list comes from the stylesheets: every `--color-*` property declared
  in a `:root` rule, in file order, so a new color in `tokens.css` cannot be
  left out. The names are collected once, during setup; the values are read on
  mount and again after every change of the `themeId` prop.
  Needed for PLAN.md section 8 (choosing the colors) and section 9 (mapping the
  tokens to Rust).
  The page layout uses the gallery chrome tokens, except inside the swatch list,
  which has no --gallery-* tokens yet. The page has no padding of its own,
  because the gallery already pads it. The sample window uses the app tokens,
  because it shows app elements.
-->

<script setup>
import { onMounted, ref, watch } from "vue";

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
      <h2 class="heading">Text sizes</h2>
      <div class="text-sample caption">--font-size-caption: The quick brown fox</div>
      <div class="text-sample body">--font-size-body: The quick brown fox</div>
      <div class="text-sample dialog-title">--font-size-dialog-title: The quick brown fox</div>
      <div class="text-sample screen-title">--font-size-screen-title: The quick brown fox</div>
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
  gap: var(--sidebar-item-gap);
}

.swatch-row {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--button-gap);
}

/* No swatch size token exists, so the row height is reused as a square. */
.swatch {
  width: var(--row-height);
  height: var(--row-height);
  border: var(--border-width) solid var(--color-border);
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
