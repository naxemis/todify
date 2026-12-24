<!--
  Checkbox widget: a square box and its label to the right of it. A click on
  the box or on the label toggles it.
  It is the counterpart of `checkbox` in Iced: the box is centered next to the
  label, hover changes only the border color of the box, and there is no
  keyboard focus of its own.
  Receives `label` (required) and `checked` (default false). Holds no state of
  its own. Emits `toggle` with the new state when clicked; the parent decides
  whether the box changes.
  A long label wraps, also inside a word, and the box stays centered next to
  it. The widget is only as wide as its content, so a click beside a short
  label does nothing.
  Counterpart in the GUI: gui/src/widgets/checkbox.rs (added on
  feat/card-properties).
-->

<script setup>
const props = defineProps({
  /** Text to the right of the box. */
  label: { type: String, required: true },
  /** Show the check mark. */
  checked: { type: Boolean, default: false },
});

const emit = defineEmits(['toggle']);
</script>

<template>
  <button
    type="button"
    class="checkbox"
    role="checkbox"
    :aria-checked="checked"
    @click="emit('toggle', !props.checked)"
  >
    <span class="box">{{ checked ? '✓' : '' }}</span>
    <span class="text">{{ label }}</span>
  </button>
</template>

<style scoped>
.checkbox {
  display: flex;
  flex-direction: row;
  align-items: center;
  align-self: flex-start;
  gap: var(--checkbox-gap);
  max-width: 100%;
  padding: 0;
  border: none;
  background: transparent;
  font-family: inherit;
  text-align: left;
  cursor: pointer;
}

.box {
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  width: var(--checkbox-size);
  height: var(--checkbox-size);
  border: var(--border-width) solid var(--color-border);
  border-radius: var(--checkbox-radius);
  background: var(--color-panel);
  /* Iced draws the mark at 0.7 of the box by default. */
  font-size: calc(var(--checkbox-size) * 0.7);
  line-height: 1;
  color: var(--color-text);
}

.checkbox:hover .box {
  border-color: var(--color-text);
}

.text {
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: var(--font-size-body);
  color: var(--color-text);
}
</style>
