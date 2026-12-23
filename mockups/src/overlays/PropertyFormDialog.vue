<!--
  Property form dialog: creates a property of a list or edits one. It is the
  Dialog frame with the title "New property" or "Edit property", a name field
  (placeholder "Property name"), the type under the label "Type" and two
  buttons, "Cancel" first and "Create" or "Save" last.
  The type is a Dropdown while creating. While editing it is plain text,
  because the type of a property never changes.
  A 'choice' property also has its options in display order: a name field
  (placeholder "Option name") with "↑", "↓" and "×" per option, and an "Add
  option" button under the last one.
  Receives `mode` ('create' or 'edit', required), `name` (required, the text in
  the name field), `kind` (required), `options` (default empty; the option
  drafts of a 'choice' property, ignored for other types) and `error` (default
  empty; a message about the options). Holds no state of its own.
  Emits `name` (the whole text of the name field), `kind` (the chosen type),
  `add-option` (no parameter), `option-name` (`{ index, name }`), `move-option`
  (`{ index, by }`, `by` is -1 for "↑" and 1 for "↓"), `remove-option` (the
  index), `submit` (no parameter; the main button or Enter in a field) and
  `cancel` (no parameter).
  It is built on Dialog.vue; the buttons are the shared Button widget
  (secondary variant; "Add option" also `fill`).
  Edge cases: the buttons of an option are never disabled, also "↑" on the
  first one and "↓" on the last one, which the parent ignores. `error` stands
  under the options, above "Add option". An empty property name shows no
  message; the app keeps the dialog open then. Many options scroll while the
  title and the buttons stay (the Dialog frame does that).
  Counterpart in the GUI: gui/src/overlays/property_form.rs (added on
  feat/card-properties).
-->

<script>
/** The name of each property type shown to the user, in the order of the menu. */
export const KIND_LABELS = Object.freeze({
  text: 'Text',
  number: 'Number',
  date: 'Date',
  priority: 'Priority',
  bool: 'Checkbox',
  choice: 'Choice',
});
</script>

<script setup>
import { computed } from 'vue';
import Button from '../widgets/Button.vue';
import Dropdown from '../widgets/Dropdown.vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** 'create' adds a new property, 'edit' changes an existing one. */
  mode: {
    type: String,
    required: true,
    validator: (value) => value === 'create' || value === 'edit',
  },
  /** Text in the name field. */
  name: { type: String, required: true },
  /** @type {import('vue').PropType<import('../fixtures/model.js').PropertyKind>} */
  kind: { type: String, required: true },
  /**
   * Option drafts in display order; a new one has no id yet.
   * @type {import('vue').PropType<{ id?: number, name: string }[]>}
   */
  options: { type: Array, default: () => [] },
  /** Message about the options; an empty string hides it. */
  error: { type: String, default: '' },
});

const emit = defineEmits([
  'name',
  'kind',
  'add-option',
  'option-name',
  'move-option',
  'remove-option',
  'submit',
  'cancel',
]);

const isEdit = computed(() => props.mode === 'edit');

const kindOptions = Object.entries(KIND_LABELS).map(([id, label]) => ({ id, label }));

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
  <Dialog :title="isEdit ? 'Edit property' : 'New property'" :buttons="buttons" @choose="choose">
    <div class="fields">
      <input
        class="field"
        type="text"
        placeholder="Property name"
        :value="name"
        @input="emit('name', $event.target.value)"
        @keydown.enter="emit('submit')"
      />
      <div class="labeled">
        <span class="label">Type</span>
        <span v-if="isEdit">{{ KIND_LABELS[kind] }}</span>
        <Dropdown v-else :options="kindOptions" :selected-id="kind" fill @select="emit('kind', $event)" />
      </div>
      <template v-if="kind === 'choice'">
        <div v-for="(option, index) in options" :key="index" class="option">
          <input
            class="field"
            type="text"
            placeholder="Option name"
            :value="option.name"
            @input="emit('option-name', { index, name: $event.target.value })"
            @keydown.enter="emit('submit')"
          />
          <Button variant="secondary" @click="emit('move-option', { index, by: -1 })">↑</Button>
          <Button variant="secondary" @click="emit('move-option', { index, by: 1 })">↓</Button>
          <Button variant="secondary" @click="emit('remove-option', index)">×</Button>
        </div>
        <span v-if="error !== ''" class="error">{{ error }}</span>
        <Button variant="secondary" fill @click="emit('add-option')">Add option</Button>
      </template>
    </div>
  </Dialog>
</template>

<style scoped>
.fields {
  display: flex;
  flex-direction: column;
  gap: var(--dialog-gap);
}

.labeled {
  display: flex;
  flex-direction: column;
  gap: var(--field-label-gap);
}

/* Same look as the section labels of the Settings screen. */
.label {
  font-size: var(--font-size-caption);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text-secondary);
}

.option {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--button-gap);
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

/* In a row with buttons the field takes what they leave. */
.option .field {
  flex: 1;
  min-width: 0;
}

.field:focus {
  border-color: var(--color-text);
}

/* Some browsers fade the placeholder; Iced draws it in the given color. */
.field::placeholder {
  color: var(--color-text-secondary);
  opacity: 1;
}

.error {
  font-size: var(--font-size-caption);
  color: var(--color-danger-button-text);
}
</style>
