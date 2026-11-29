<!--
  Scene frame: draws one scene inside a box that imitates the application
  window (640×480, tokens `--frame-width` and `--frame-height`, which must match
  `window_size` in gui/src/main.rs). The screen of the scene fills the frame
  completely, like a window in Iced: the screen has no size of its own.
  Receives `scene` (required): a `Scene` record from `./scenes.js`. The frame
  renders `scene.screen` with `scene.props` and binds `scene.events`. The screen
  has `scene.id` as its key, so after the scene changes the screen is mounted
  anew and carries no state of the previous one, for example a scroll position.
  Holds no state of its own and emits nothing: the events of the screen are
  handled by the scene itself.
  The frame is the positioning context for the overlay layer. The overlay of
  the scene is not rendered yet.
  Counterpart in the GUI: the application window (`window_size` in
  gui/src/main.rs).
-->

<script setup>
defineProps({
  /** The scene to render, a `Scene` record from `./scenes.js`. */
  scene: { type: Object, required: true },
});
</script>

<template>
  <div class="frame">
    <component
      :is="scene.screen"
      :key="scene.id"
      v-bind="scene.props"
      v-on="scene.events"
    />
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
</style>
