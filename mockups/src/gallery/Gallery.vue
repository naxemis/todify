<!--
  Scene gallery: a list of entries on the left and the selected one on the
  right: the frame with a scene, the token preview, or all scenes at once. The
  left column is a column of groups: "Theme" (a header and one button per
  theme), "Tokens" and "All scenes" (two entries, no header), and "Scenes" (a
  header and the scene list).
  "Tokens" shows `TokenPreview` in place of the frame and gets the theme id, so
  it can read the values again after a theme change.
  "All scenes" renders every scene through `SceneFrame`, one below another in
  the order of `scenes`, each under its label. The frames follow the theme
  switch like the single one. A click on a label selects that scene alone.
  The ids of these two entries, 'tokens' and 'all', are reserved: a scene with
  one of them is reported with `console.error` at startup.
  Themes come from `themes` in `../fixtures/index.js` (`fixtures/themes.js`);
  the first one, 'dark-blue', is the default. The selected theme id is the second
  piece of state, `themeId`. It is not kept in the hash or in localStorage, so
  a reload returns to the default theme. Every change of it, and the initial
  value set synchronously during setup, writes the id to the `data-theme`
  attribute of <html>, so the tokens cascade over the whole page and the frame.
  The attribute is removed on unmount so HMR does not leave the old state. The
  default theme has no [data-theme] block in `tokens.css` (its colors are in
  `:root`); every other theme has its own block.
  The `theme` prop of the Settings scenes describes the state of the screen,
  not the colors of the gallery, and is unrelated to this switch.
  The theme buttons are native buttons like the scene items, not the Dropdown
  or Button widgets: the gallery chrome is not part of the app.
  The first piece of state is `selectedId`, the id of the selected entry: a
  scene id, 'tokens', or 'all'. The record of a scene is never kept in the state: it is
  computed from the id by a lookup in `scenes`, because the records are frozen
  (see `./scenes.js`).
  The selected entry comes from the URL hash (for example `#list-delete-confirm`,
  `#tokens`, or `#all`), which is read synchronously during setup, so the first scene
  never flashes before the right one. Data flows one way: a click on a list item only sets
  `location.hash`, the `hashchange` listener is the only place that changes the
  id after startup, and the id changes the view. So Back/Forward and a typed
  address behave exactly like a click. A missing or unknown hash selects the
  first scene and rewrites the hash with `history.replaceState`, which creates
  no history entry (so Back does not return to the bad hash) and fires no
  `hashchange`, and so the address always shows the selected entry.
  After the start the left column is scrolled so the selected item is visible.
  `idFromHash` is the one place that decides which hashes are valid.
  The left column has a fixed width, stays in view while the page scrolls, and
  scrolls vertically on its own when the scenes do not fit the height of the
  browser window. Scene names stay on one line and
  are clipped without an ellipsis, like list names in the Sidebar widget. The
  frame never shrinks when the window is narrow.
  Edge case: no scenes shows "No scenes" instead of the frame, also for "All
  scenes", and leaves the hash and the history untouched; "Tokens" still works.
  This is a preview tool for the browser only, it has no counterpart in Iced.
-->

<script setup>
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { themes } from '../fixtures/index.js';
import SceneFrame from './SceneFrame.vue';
import { scenes } from './scenes.js';
import TokenPreview from './TokenPreview.vue';

// Reserved ids of the "Tokens" and "All scenes" entries; no scene may use them.
const TOKENS_ID = 'tokens';
const ALL_ID = 'all';
const RESERVED_IDS = [TOKENS_ID, ALL_ID];

for (const id of RESERVED_IDS) {
  if (scenes.some((scene) => scene.id === id)) {
    console.error(`Scene id "${id}" is reserved for a gallery entry`);
  }
}

/**
 * Turns hash text into a valid id: drops the leading "#" and returns the id if
 * it is reserved or a scene with it exists, otherwise null.
 */
function idFromHash(hash) {
  const id = hash.replace(/^#/, '');
  return RESERVED_IDS.includes(id) || scenes.some((scene) => scene.id === id) ? id : null;
}

/**
 * Reads the selected id from the current hash. For a missing or unknown hash it
 * selects the first scene and replaces the hash (no new history entry, no
 * `hashchange`). With no scenes it returns null and touches nothing.
 */
function readSelectedId() {
  const id = idFromHash(location.hash);
  if (id !== null || scenes.length === 0) {
    return id;
  }
  history.replaceState(null, '', `#${scenes[0].id}`);
  return scenes[0].id;
}

// Only the id is reactive state; `scenes` is frozen on purpose.
const selectedId = ref(readSelectedId());

const selectedScene = computed(() => scenes.find((scene) => scene.id === selectedId.value));

// The first theme is the default one, the colors of `:root` in tokens.css.
const themeId = ref(themes[0].id);

// Synchronous, so the first render already has the attribute; then on every change.
document.documentElement.dataset.theme = themeId.value;
watch(themeId, (id) => {
  document.documentElement.dataset.theme = id;
});

const column = ref(null);

// A click only changes the hash; the `hashchange` listener updates the state.
function select(id) {
  location.hash = id;
}

function onHashChange() {
  selectedId.value = readSelectedId();
}

onMounted(() => {
  window.addEventListener('hashchange', onHashChange);
  // By id, because the selected theme button has `aria-current` too.
  column.value
    ?.querySelector(`[data-id="${selectedId.value}"]`)
    ?.scrollIntoView({ block: 'nearest' });
});

onUnmounted(() => {
  window.removeEventListener('hashchange', onHashChange);
  delete document.documentElement.dataset.theme;
});
</script>

<template>
  <div class="gallery">
    <div ref="column" class="column">
      <div class="group">
        <div class="group-header">Theme</div>
        <button
          v-for="theme in themes"
          :key="theme.id"
          type="button"
          class="item"
          :class="{ selected: theme.id === themeId }"
          :aria-current="theme.id === themeId ? 'true' : undefined"
          @click="themeId = theme.id"
        >
          {{ theme.label }}
        </button>
      </div>
      <div class="group">
        <div class="group-header">Other</div>
        <button
          type="button"
          class="item"
          :class="{ selected: selectedId === TOKENS_ID }"
          :aria-current="selectedId === TOKENS_ID ? 'true' : undefined"
          :data-id="TOKENS_ID"
          @click="select(TOKENS_ID)"
        >
          Tokens
        </button>
        <button
          type="button"
          class="item"
          :class="{ selected: selectedId === ALL_ID }"
          :aria-current="selectedId === ALL_ID ? 'true' : undefined"
          :data-id="ALL_ID"
          @click="select(ALL_ID)"
        >
          All scenes
        </button>
      </div>
      <div class="group">
        <div class="group-header">Scenes</div>
        <button
          v-for="scene in scenes"
          :key="scene.id"
          :data-id="scene.id"
          type="button"
          class="item"
          :class="{ selected: scene.id === selectedId }"
          :aria-current="scene.id === selectedId ? 'true' : undefined"
          @click="select(scene.id)"
        >
          {{ scene.label }}
        </button>
      </div>
    </div>
    <div class="preview">
      <TokenPreview v-if="selectedId === TOKENS_ID" :theme-id="themeId" />
      <div v-else-if="selectedId === ALL_ID && scenes.length > 0" class="all-scenes">
        <div v-for="scene in scenes" :key="scene.id" class="all-scenes-block">
          <button type="button" class="all-scenes-label" @click="select(scene.id)">
            {{ scene.label }}
          </button>
          <SceneFrame :scene="scene" />
        </div>
      </div>
      <SceneFrame v-else-if="selectedScene" :scene="selectedScene" />
      <div v-else class="empty">No scenes</div>
    </div>
  </div>
</template>

<style scoped>
.gallery {
  box-sizing: border-box;
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: var(--gallery-column-gap);
  padding: var(--gallery-page-padding);
}

/*
 * Fixed width; scrolls when the scenes are taller than the window minus the page padding.
 * Sticky, so the theme buttons stay in view while the page scrolls.
 */
.column {
  position: sticky;
  top: var(--gallery-page-padding);
  box-sizing: border-box;
  flex: none;
  display: flex;
  flex-direction: column;
  gap: var(--gallery-group-gap);
  width: var(--gallery-sidebar-width);
  max-height: calc(100vh - 2 * var(--gallery-page-padding));
  background: var(--color-sidebar);
  overflow-x: hidden;
  overflow-y: auto;
}

.group {
  display: flex;
  flex-direction: column;
  gap: var(--gallery-item-gap);
}

.group-header {
  font-size: var(--font-size-caption);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text-secondary);
}

/* Native button without the browser look: everything is reset or inherited. */
.item {
  box-sizing: border-box;
  flex-shrink: 0;
  height: var(--gallery-item-height);
  padding: 0 var(--gallery-item-padding-x);
  border: none;
  border-radius: var(--gallery-item-radius);
  background: transparent;
  font: inherit;
  font-size: var(--font-size-body);
  color: var(--color-text);
  text-align: left;
  white-space: nowrap;
  overflow: hidden;
  cursor: pointer;
}

/* Hover applies only to unselected items, so selection wins regardless of rule order. */
.item:not(.selected):hover {
  background: var(--color-row-hover);
}

.item.selected {
  background: var(--color-row-selected);
}

/* Never shrinks: the frame has a fixed size. The token preview and all scenes are taller; the page scrolls. */
.preview {
  flex: none;
}

.all-scenes {
  display: flex;
  flex-direction: column;
  gap: var(--gallery-all-scenes-gap);
}

/* The label keeps the width of its text, so only the text is clickable. */
.all-scenes-block {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--gallery-all-scenes-label-gap);
}

/* Native button without the browser look, like `.item`. */
.all-scenes-label {
  padding: 0;
  border: none;
  background: transparent;
  font: inherit;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
  text-align: left;
  cursor: pointer;
}

.empty {
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}
</style>
