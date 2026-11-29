<script setup>
import TokenPreview from "./TokenPreview.vue";
import WidgetPreview from "./WidgetPreview.vue";
import OverlayPreview from "./OverlayPreview.vue";
import ScreenPreview from "./ScreenPreview.vue";
import SceneFrame from "../gallery/SceneFrame.vue";
import { scenes } from "../gallery/scenes.js";
</script>

<template>
  <!-- Temporary, until step 4: the gallery will replace this single scene. -->
  <SceneFrame :scene="scenes[0]" />
  <TokenPreview />
  <WidgetPreview />
  <OverlayPreview />
  <ScreenPreview />
</template>
