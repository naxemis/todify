<script setup>
import TokenPreview from "./TokenPreview.vue";
import WidgetPreview from "./WidgetPreview.vue";
import OverlayPreview from "./OverlayPreview.vue";
import ScreenPreview from "./ScreenPreview.vue";
import Gallery from "../gallery/Gallery.vue";
</script>

<template>
  <!-- Temporary, until step 11: the old previews stay below the gallery until then. -->
  <Gallery />
  <TokenPreview />
  <WidgetPreview />
  <OverlayPreview />
  <ScreenPreview />
</template>
