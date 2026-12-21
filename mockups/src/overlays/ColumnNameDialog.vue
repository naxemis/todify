<!--
  Column name dialog: asks for the name of a new column or the new name of an
  existing one. It is the Dialog frame with a title, one text field and two
  buttons, "Cancel" first and "Create" or "Rename" last (the main action comes
  last).
  Receives `mode` ('create' or 'rename', required) and `name` (required, the
  text in the field). The title is "New column" or "Rename column", the field
  has the placeholder "Column name" and fills the whole width of the dialog, and
  the cancel button is secondary and the main one primary. Holds no state of its
  own. Emits `name` (the whole text of the field, on every change), `submit`
  (no parameter; the main button or Enter in the field) and `cancel` (no
  parameter).
  It is built on Dialog.vue and has no look of its own besides the field. It
  does not know which column it names; the parent decides what each event means.
  Edge cases: a click on the backdrop does not close the dialog, and Esc is not
  handled. The dialog does not check the name and shows no message for an empty
  one; the app keeps the dialog open then. It never disables a button.
  Counterpart in the GUI: gui/src/overlays/column_name.rs (added on feat/gui-columns).
-->

<script setup>
import { computed } from 'vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** 'create' names a new column, 'rename' renames an existing one. */
  mode: {
    type: String,
    required: true,
    validator: (value) => value === 'create' || value === 'rename',
  },
  /** Text in the field. */
  name: { type: String, required: true },
});

const emit = defineEmits(['name', 'submit', 'cancel']);

const isRename = computed(() => props.mode === 'rename');

const buttons = computed(() => [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'submit', label: isRename.value ? 'Rename' : 'Create', variant: 'primary' },
]);

/** Passes the frame's choice on as the matching event. */
function choose(id) {
  if (id === 'submit') {
    emit('submit');
  } else {
    emit('cancel');
  }
}
</script>

<template>
  <Dialog :title="isRename ? 'Rename column' : 'New column'" :buttons="buttons" @choose="choose">
    <input
      class="field"
      type="text"
      placeholder="Column name"
      :value="name"
      @input="emit('name', $event.target.value)"
      @keydown.enter="emit('submit')"
    />
  </Dialog>
</template>

<style scoped>
/* Counterpart of text_input in Iced. Focus changes only the border color. */
.field {
  box-sizing: border-box;
  width: 100%;
  height: var(--row-height);
  padding: 0 var(--row-padding-x);
  background: var(--color-panel);
  border: var(--border-width) solid var(--color-border);
  border-radius: var(--text-field-radius);
  outline: none;
  font-family: inherit;
  font-size: var(--font-size-body);
  color: var(--color-text);
}

.field:focus {
  border-color: var(--color-text);
}

/* Some browsers fade the placeholder; Iced draws it in the given color. */
.field::placeholder {
  color: var(--color-text-secondary);
  opacity: 1;
}
</style>
