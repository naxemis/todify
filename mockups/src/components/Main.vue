<script setup>
import WidgetPreview from "./WidgetPreview.vue";
import OverlayPreview from "./OverlayPreview.vue";
import ScreenPreview from "./ScreenPreview.vue";
import Gallery from "../gallery/Gallery.vue";
</script>

<template>
  <!-- Temporary, until step 11: the old widget, overlay, and screen previews stay
       below the gallery. The token preview is already part of the gallery. -->
  <Gallery />
  <WidgetPreview />
  <OverlayPreview />
  <ScreenPreview />
</template>
