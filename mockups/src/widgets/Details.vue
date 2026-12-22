<!--
  Details widget: hides a technical detail (for example a path and a system
  message) behind a text switch. A left-aligned column: first the switch,
  "More details" or "Hide details", and under it, only when expanded, the
  detail. Used by the error dialog and the toast.
  Receives `detail` (required) and `expanded` (default false). Holds no state of
  its own. Emits `toggle`, without a parameter, when the switch is clicked; the
  parent decides whether the section opens or closes.
  The switch is the shared Button widget (secondary variant, compact), so it
  reads as a line of plain text. The detail is smaller and lighter, and it
  wraps, including long paths without spaces.
  An empty `detail` is the caller's case: it does not render this widget at all.
  Counterpart in the GUI: gui/src/widgets/details.rs.
-->

<script setup>
import Button from './Button.vue';

defineProps({
  /** Technical description of the error. */
  detail: { type: String, required: true },
  /** Show the detail under the switch. */
  expanded: { type: Boolean, default: false },
});

const emit = defineEmits(['toggle']);
</script>

<template>
  <div class="details">
    <Button variant="secondary" compact @click="emit('toggle')">
      {{ expanded ? 'Hide details' : 'More details' }}
    </Button>
    <div v-if="expanded" class="detail">{{ detail }}</div>
  </div>
</template>

<style scoped>
/* In Iced: a column with spacing DETAILS_GAP, aligned to the left. */
.details {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: var(--details-gap);
}

.detail {
  overflow-wrap: anywhere;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}
</style>
