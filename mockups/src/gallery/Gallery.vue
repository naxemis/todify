<!--
  Scene gallery: a list of scenes on the left and the frame with the selected
  scene on the right. The left column is a column of groups; for now it has one
  group, the scene list. The theme picker and the "Tokens" entry will be added
  above it later.
  Holds one piece of state: `selectedId`, the id of the selected scene, the
  first scene by default. The record of the scene is never kept in the state:
  it is computed from the id by a lookup in `scenes`, because the records are
  frozen (see `./scenes.js`). A click on a list item sets the id. The URL hash
  is not handled yet; it comes in step 8.
  The left column has a fixed width and scrolls vertically when the scenes do
  not fit the height of the browser window. Scene names stay on one line and
  are clipped without an ellipsis, like list names in the Sidebar widget. The
  frame never shrinks when the window is narrow.
  Edge case: no scenes shows "No scenes" instead of the frame.
  This is a preview tool for the browser only, it has no counterpart in Iced.
-->

<script setup>
import { computed, ref } from 'vue';
import SceneFrame from './SceneFrame.vue';
import { scenes } from './scenes.js';

// Only the id is reactive state; `scenes` is frozen on purpose.
const selectedId = ref(scenes[0]?.id ?? null);

const selectedScene = computed(() => scenes.find((scene) => scene.id === selectedId.value));
</script>

<template>
  <div class="gallery">
    <div class="column">
      <div class="group">
        <button
          v-for="scene in scenes"
          :key="scene.id"
          type="button"
          class="item"
          :class="{ selected: scene.id === selectedId }"
          :aria-current="scene.id === selectedId ? 'true' : undefined"
          @click="selectedId = scene.id"
        >
          {{ scene.label }}
        </button>
      </div>
    </div>
    <div class="preview">
      <SceneFrame v-if="selectedScene" :scene="selectedScene" />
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

/* Fixed width; scrolls when the scenes are taller than the window minus the page padding. */
.column {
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

/* The frame has a fixed size; the preview must not shrink below it. */
.preview {
  flex: none;
}

.empty {
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}
</style>
