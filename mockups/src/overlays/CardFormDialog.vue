<!--
  Card form dialog: asks for the name and description of a new card or edits
  those of an existing one. It is the Dialog frame with a title, a name field, a
  description field and two buttons, "Cancel" first and "Create" or "Save" last
  (the main action comes last).
  Receives `mode` ('create' or 'edit', required), `name` and `description` (both
  required, the text in the fields). The title is "New card" or "Edit card", the
  fields have the placeholders "Card name" and "Description" and fill the whole
  width of the dialog, and the cancel button is secondary and the main one
  primary. The description field has a fixed height; its text wraps and scrolls
  inside it, with no scrollbar and no resize handle. Holds no state of its own.
  Emits `name` and `description` (the whole text of the field, on every change),
  `submit` (no parameter; the main button or Enter in the name field) and
  `cancel` (no parameter). Enter in the description field starts a new line and
  does not submit.
  It is built on Dialog.vue and has no look of its own besides the fields. It
  does not know which card it edits; the parent decides what each event means.
  Edge cases: a click on the backdrop does not close the dialog, and Esc is not
  handled. The dialog does not check the name and shows no message for an empty
  one; the app keeps the dialog open then. An empty description is valid. It
  never disables a button. The dialog never scrolls, only the description field
  does.
  Note for the GUI: the description field is a `text_editor` in Iced, which
  keeps its state (`text_editor::Content`) in App, so feat/gui-cards must plan
  for it in the dialog state. A word longer than the field needs
  `Wrapping::WordOrGlyph`.
  Counterpart in the GUI: gui/src/overlays/card_form.rs (added on feat/gui-cards).
-->

<script setup>
import { computed } from 'vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** 'create' adds a new card, 'edit' changes an existing one. */
  mode: {
    type: String,
    required: true,
    validator: (value) => value === 'create' || value === 'edit',
  },
  /** Text in the name field. */
  name: { type: String, required: true },
  /** Text in the description field. */
  description: { type: String, required: true },
});

const emit = defineEmits(['name', 'description', 'submit', 'cancel']);

const isEdit = computed(() => props.mode === 'edit');

const buttons = computed(() => [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'submit', label: isEdit.value ? 'Save' : 'Create', variant: 'primary' },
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
  <Dialog :title="isEdit ? 'Edit card' : 'New card'" :buttons="buttons" @choose="choose">
    <div class="fields">
      <input
        class="field"
        type="text"
        placeholder="Card name"
        :value="name"
        @input="emit('name', $event.target.value)"
        @keydown.enter="emit('submit')"
      />
      <textarea
        class="field area"
        placeholder="Description"
        :value="description"
        @input="emit('description', $event.target.value)"
      />
    </div>
  </Dialog>
</template>

<style scoped>
.fields {
  display: flex;
  flex-direction: column;
  gap: var(--dialog-gap);
}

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

/* Counterpart of text_editor in Iced, which draws no scrollbar. */
.area {
  height: var(--text-area-height);
  padding: var(--text-area-padding-y) var(--row-padding-x);
  line-height: var(--line-height);
  overflow-wrap: anywhere;
  resize: none;
  scrollbar-width: none;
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
