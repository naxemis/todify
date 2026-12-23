<!--
  Card form dialog: asks for the name, description and property values of a new
  card or edits those of an existing one. It is the Dialog frame with a title, a
  name field, a description field, one labeled field per property of the list
  and two buttons, "Cancel" first and "Create" or "Save" last (the main action
  comes last).
  Receives `mode` ('create' or 'edit', required), `name` and `description` (both
  required, the text in the fields). The title is "New card" or "Edit card", the
  fields have the placeholders "Card name" and "Description" and fill the whole
  width of the dialog, and the cancel button is secondary and the main one
  primary. The description field has a fixed height; its text wraps and scrolls
  inside it, with no scrollbar and no resize handle. Holds no state of its own.
  Receives `properties` (default empty, in display order), `values` (default
  empty; property id to the content of its field) and `errors` (default empty;
  property id to the message under its field). A 'text', 'number' or 'date'
  property is a text field, the date one with the placeholder "YYYY-MM-DD". A
  'priority' or 'choice' property is a Dropdown over the full width whose first
  entry is "None"; its value is the priority or the option id, and a missing
  value shows "None". A 'bool' property is a Checkbox whose label is the name
  of the property, with no label above it; its value is `true`, and a missing
  value leaves it unchecked.
  Emits `name` and `description` (the whole text of the field, on every change),
  `property` (`{ propertyId, value }`, the new content of one property field;
  `value` is null for "None" and for an unchecked box), `submit` (no parameter; the main button or Enter
  in the name field or a property text field) and `cancel` (no parameter). Enter in the description field starts a new line and
  does not submit.
  It is built on Dialog.vue and has no look of its own besides the fields. It
  does not know which card it edits; the parent decides what each event means.
  Edge cases: a click on the backdrop does not close the dialog, and Esc is not
  handled. The dialog does not check the name and shows no message for an empty
  one; the app keeps the dialog open then. An empty description is valid, and so
  is an empty property field: the card then has no value for it. It never
  disables a button. A list without properties gives only the name and the
  description. The description field scrolls by itself; when all the fields
  together are taller than `--dialog-body-max-height`, the Dialog frame scrolls
  them. Long property names wrap; a long option name is clipped by the
  Dropdown.
  Note for the GUI: the description field is a `text_editor` in Iced, which
  keeps its state (`text_editor::Content`) in App, so feat/gui-cards must plan
  for it in the dialog state. A word longer than the field needs
  `Wrapping::WordOrGlyph`.
  Counterpart in the GUI: gui/src/overlays/card_form.rs (added on feat/gui-cards).
-->

<script setup>
import { computed } from 'vue';
import Checkbox from '../widgets/Checkbox.vue';
import Dropdown from '../widgets/Dropdown.vue';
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
  /** @type {import('vue').PropType<import('../fixtures/model.js').Property[]>} */
  properties: { type: Array, default: () => [] },
  /**
   * Property id to the content of its field.
   * @type {import('vue').PropType<Record<number, string | number | boolean>>}
   */
  values: { type: Object, default: () => ({}) },
  /**
   * Property id to the message under its field.
   * @type {import('vue').PropType<Record<number, string>>}
   */
  errors: { type: Object, default: () => ({}) },
});

const emit = defineEmits(['name', 'description', 'property', 'submit', 'cancel']);

// Dropdown ids are strings, and no priority or option id reads "none".
const NONE = 'none';
const PRIORITIES = ['Low', 'Medium', 'High'];

const isEdit = computed(() => props.mode === 'edit');

const buttons = computed(() => [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'submit', label: isEdit.value ? 'Save' : 'Create', variant: 'primary' },
]);

/** True for the types chosen from a Dropdown. */
function isChosen(property) {
  return property.kind === 'priority' || property.kind === 'choice';
}

/** The Dropdown entries of a 'priority' or 'choice' property. */
function entries(property) {
  const choices =
    property.kind === 'priority'
      ? PRIORITIES.map((priority) => ({ id: priority, label: priority }))
      : property.options.map((option) => ({ id: String(option.id), label: option.name }));
  return [{ id: NONE, label: 'None' }, ...choices];
}

/** Turns a Dropdown id back into the value of the property. */
function select(property, id) {
  let value = id === NONE ? null : id;
  if (value !== null && property.kind === 'choice') {
    value = Number(value);
  }
  emit('property', { propertyId: property.id, value });
}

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
      <div v-for="property in properties" :key="property.id" class="property">
        <Checkbox
          v-if="property.kind === 'bool'"
          :label="property.name"
          :checked="values[property.id] === true"
          @toggle="emit('property', { propertyId: property.id, value: $event || null })"
        />
        <span v-if="property.kind !== 'bool'" class="label">{{ property.name }}</span>
        <Dropdown
          v-if="isChosen(property)"
          :options="entries(property)"
          :selected-id="String(values[property.id] ?? NONE)"
          fill
          @select="select(property, $event)"
        />
        <input
          v-else-if="property.kind !== 'bool'"
          class="field"
          type="text"
          :placeholder="property.kind === 'date' ? 'YYYY-MM-DD' : ''"
          :value="values[property.id] ?? ''"
          @input="emit('property', { propertyId: property.id, value: $event.target.value })"
          @keydown.enter="emit('submit')"
        />
        <span v-if="errors[property.id]" class="error">{{ errors[property.id] }}</span>
      </div>
    </div>
  </Dialog>
</template>

<style scoped>
.fields {
  display: flex;
  flex-direction: column;
  gap: var(--dialog-gap);
}

.property {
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

.error {
  font-size: var(--font-size-caption);
  color: var(--color-danger-button-text);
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
