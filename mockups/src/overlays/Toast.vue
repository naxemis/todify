<!--
  Toast: a short warning that does not need a decision, for example that the
  lists were recovered from a backup. A column: a first row with the title and
  a "×" button, the message below it and, under them, an optional technical
  detail. There is no icon.
  The title has the warning color (`--color-toast-title`) and the message has
  the secondary text color.
  Receives `title` and `message` (both required), `detail` (default "") and
  `detailExpanded` (default false). Holds no state of its own.
  Emits `dismiss`, without a parameter, when the "×" button is clicked, and
  `toggle-detail`, also without one, when the details switch is clicked; the
  parent decides what happens next. In the GUI the toast also disappears by
  itself after a while; the mockup is static and stays visible. Only one toast
  is visible at a time; the queue of warnings belongs to `App`, not to the
  toast.
  The toast draws only its own box: the position on the screen belongs to the
  overlay layer, not to the toast.
  The box has a `--color-border` outline, like the Dropdown menu, so it stands
  out from the surface under it.
  The detail is hidden in the shared Details widget, `--toast-details-gap`
  below the message. An empty `detail` renders no section at all.
  The width follows the widest line (title row, message, details switch or open
  detail), up to `--toast-max-width`; past the maximum the text wraps. There is
  no minimum width because Iced's `container` has only `max_width`.
  Edge cases: a long title and a long message wrap, including long paths
  without spaces; the "×" stays at the top right, level with the first line
  of the title.
  The "×" is the shared Button widget (secondary variant, compact). Compact
  means no padding, so the "×" is a plain line of text like the title and
  needs no offsets: every inset of the toast is --toast-padding.
  Counterpart in the GUI: gui/src/overlays/toast.rs.
-->

<script setup>
import Button from '../widgets/Button.vue';
import Details from '../widgets/Details.vue';

defineProps({
  /** Title of the warning. */
  title: { type: String, required: true },
  /** Text of the warning. */
  message: { type: String, required: true },
  /** Technical description of the problem; an empty string hides it. */
  detail: { type: String, default: '' },
  /** Show the detail instead of only the "More details" switch. */
  detailExpanded: { type: Boolean, default: false },
});

const emit = defineEmits(['dismiss', 'toggle-detail']);
</script>

<template>
  <div class="toast">
    <div class="header">
      <div class="title">{{ title }}</div>
      <div class="close">
        <Button variant="secondary" compact @click="emit('dismiss')">×</Button>
      </div>
    </div>
    <div class="body">
      <div class="message">{{ message }}</div>
      <Details
        v-if="detail !== ''"
        :detail="detail"
        :expanded="detailExpanded"
        @toggle="emit('toggle-detail')"
      />
    </div>
  </div>
</template>

<style scoped>
.toast {
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: var(--toast-gap);
  width: fit-content;
  max-width: var(--toast-max-width);
  padding: var(--toast-padding);
  background: var(--color-panel);
  border: var(--border-width) solid var(--color-border);
  border-radius: var(--toast-radius);
  box-shadow: 0 var(--overlay-shadow-offset-y) var(--overlay-shadow-blur) var(--color-shadow);
}

/* The message and the details, with their own, larger gap. The header stays
   outside: it fills the width in Iced, so a nested column holding it would
   fill too and no longer count toward the width of the toast. */
.body {
  display: flex;
  flex-direction: column;
  gap: var(--toast-details-gap);
}

/* The title and the "×" have the same line height, so aligning them to the
   top puts the "×" level with the first line of the title. In Iced: a row
   aligned to the top with spacing TOAST_CLOSE_GAP. */
.header {
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: var(--toast-close-gap);
}

/* Takes the rest of the width; `min-width: 0` lets the flex item shrink so long words wrap. */
.title {
  flex: 1;
  min-width: 0;
  font-size: var(--font-size-body);
  font-weight: var(--font-weight-semibold);
  color: var(--color-toast-title);
  overflow-wrap: anywhere;
}

/* Never shrinks, so the "×" keeps its size next to a long title. */
.close {
  flex: none;
}

.message {
  font-size: var(--font-size-body);
  color: var(--color-text-secondary);
  overflow-wrap: anywhere;
}
</style>
