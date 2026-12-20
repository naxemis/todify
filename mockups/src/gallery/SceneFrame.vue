<!--
  Scene frame: draws one scene inside a box that imitates the application
  window (640×480, tokens `--frame-width` and `--frame-height`, which must match
  `window_size` in gui/src/main.rs). The screen of the scene fills the frame
  completely, like a window in Iced: the screen has no size of its own.
  Receives `scene` (required): a `Scene` record from `./scenes.js`. The frame
  renders `scene.screen` with `scene.props` and binds `scene.events`. The screen
  has `scene.id` as its key, so after the scene changes the screen is mounted
  anew and carries no state of the previous one, for example a scroll position.
  Holds no state of its own and emits nothing: the events of the screen and of
  the overlay are handled by the scene itself.
  The overlay layer is the only departure from flexbox. When `scene.overlay`
  exists, a layer is positioned absolutely over the whole frame, above the
  screen. It is the counterpart of `stack!` in Iced: the screen at the bottom,
  the layer on top. The layer holds `overlay.component` with `overlay.props`
  and `overlay.events`; like the screen, it has `scene.id` as its key. The kind
  of the overlay decides the layer:
    - 'dialog': a backdrop (`--color-backdrop`) and the content centered on
      both axes. The layer takes every click, so the screen below cannot be
      clicked, like `opaque` in Iced.
    - 'toast': no backdrop, the content in the bottom right corner at
      `--toast-offset` from the edges. The layer lets clicks through to the
      screen below and only the toast takes them, because in Iced a toast
      blocks nothing.
    - 'menu': no backdrop, the top left corner of the content at
      `overlay.position` (`{ x, y }` in pixels from the top left corner of the
      frame), applied as padding of the layer. The layer takes every click, so
      the screen below cannot be clicked while the menu is open.
  Any other kind renders no overlay and logs an error once per scene change.
  Counterpart in the GUI: the application window (`window_size` in
  gui/src/main.rs).
-->

<script setup>
import { computed, watch } from 'vue';

const props = defineProps({
  /** The scene to render, a `Scene` record from `./scenes.js`. */
  scene: { type: Object, required: true },
});

/** Layer class for each known overlay kind. */
const layerClasses = {
  dialog: 'layer-dialog',
  toast: 'layer-toast',
  menu: 'layer-menu',
};

/** Class of the overlay layer, or null when there is no overlay or its kind is unknown. */
const layerClass = computed(() => {
  const overlay = props.scene.overlay;
  if (!overlay || !Object.hasOwn(layerClasses, overlay.kind)) {
    return null;
  }
  return layerClasses[overlay.kind];
});

/** Inline style that places a menu at `overlay.position`; null for other kinds. */
const layerStyle = computed(() => {
  const overlay = props.scene.overlay;
  if (overlay?.kind !== 'menu' || !overlay.position) {
    return null;
  }
  const { x, y } = overlay.position;
  return { paddingLeft: `${x}px`, paddingTop: `${y}px` };
});

// A watcher runs when the scene changes, not on every render, so an unknown
// kind is reported once per scene.
watch(
  () => props.scene,
  (scene) => {
    if (scene.overlay && !Object.hasOwn(layerClasses, scene.overlay.kind)) {
      console.error(
        `Scene "${scene.id}": unknown overlay kind "${scene.overlay.kind}"`,
      );
    }
  },
  { immediate: true },
);
</script>

<template>
  <div class="frame">
    <component
      :is="scene.screen"
      :key="scene.id"
      v-bind="scene.props"
      v-on="scene.events"
    />
    <div v-if="layerClass" class="layer" :class="layerClass" :style="layerStyle">
      <component
        :is="scene.overlay.component"
        :key="scene.id"
        v-bind="scene.overlay.props"
        v-on="scene.overlay.events"
      />
    </div>
  </div>
</template>

<style scoped>
.frame {
  position: relative;
  width: var(--frame-width);
  height: var(--frame-height);
  background: var(--color-window);
  /* Outline takes no layout space, so the inside stays exactly the given size. */
  outline: var(--border-width) solid var(--color-border);
  overflow: hidden;
}

/* Covers the whole frame, like the top child of `stack!`. */
.layer {
  position: absolute;
  inset: 0;
  display: flex;
}

/* Dims the screen and centers the content on both axes. The layer takes every click. */
.layer-dialog {
  align-items: center;
  justify-content: center;
  background: var(--color-backdrop);
}

/* No backdrop; the content sits in the bottom right corner. */
.layer-toast {
  align-items: flex-end;
  justify-content: flex-end;
  padding: var(--toast-offset);
  /* Clicks go through the empty layer to the screen; only the toast takes them. */
  pointer-events: none;
}

.layer-toast > :deep(*) {
  pointer-events: auto;
}

/* No backdrop; the padding from `layerStyle` places the menu. */
.layer-menu {
  align-items: flex-start;
  justify-content: flex-start;
}
</style>
