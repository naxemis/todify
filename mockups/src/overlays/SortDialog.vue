<!--
  Sort dialog: chooses how the cards of a list are sorted. It is the Dialog
  frame with the title "Sort cards", a Dropdown under the label "Property" with
  "None" and the properties of the list in their order, a Dropdown under the
  label "Direction" ("Ascending", "Descending") and two buttons, "Cancel" first
  and "Apply" last.
  "None" stands for no sort: applying it brings back the manual order. There is
  nothing to choose a direction for then, so "Direction" is not shown.
  Receives `properties` (required, in display order; the `Property` typedef of
  `../fixtures/model.js`), `propertyId` (id of the chosen property, default
  null, which is "None") and `direction` ('ascending', the default, or
  'descending'). Holds no state of its own.
  Emits `property` (id of the chosen property, or null for "None"), `direction`
  (the chosen direction), `submit` (no parameter) and `cancel` (no parameter).
  It is built on Dialog.vue; the buttons are those of the Dialog frame.
  Edge cases: a long property name stays on one line and is clipped (the
  Dropdown does that). Names may repeat, so the choice goes by id.
  Counterpart in the GUI: gui/src/overlays/sort_form.rs (added on
  feat/card-sorting).
-->

<script setup>
import { computed } from 'vue';
import Dropdown from '../widgets/Dropdown.vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').Property[]>} */
  properties: { type: Array, required: true },
  /** Id of the chosen property, or null for "None". */
  propertyId: { type: Number, default: null },
  /** @type {import('vue').PropType<import('../fixtures/model.js').ListSort['direction']>} */
  direction: {
    type: String,
    default: 'ascending',
    validator: (value) => value === 'ascending' || value === 'descending',
  },
});

const emit = defineEmits(['property', 'direction', 'submit', 'cancel']);

// Dropdown takes string ids, and "None" needs one that no property id turns into.
const NONE_ID = 'none';

const propertyOptions = computed(() => [
  { id: NONE_ID, label: 'None' },
  ...props.properties.map((property) => ({ id: String(property.id), label: property.name })),
]);

const DIRECTION_OPTIONS = [
  { id: 'ascending', label: 'Ascending' },
  { id: 'descending', label: 'Descending' },
];

const BUTTONS = [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'submit', label: 'Apply', variant: 'primary' },
];

/** Turns the chosen Dropdown id back into a property id or null. */
function chooseProperty(id) {
  emit('property', id === NONE_ID ? null : Number(id));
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
  <Dialog title="Sort cards" :buttons="BUTTONS" @choose="choose">
    <div class="fields">
      <div class="labeled">
        <span class="label">Property</span>
        <Dropdown
          :options="propertyOptions"
          :selected-id="propertyId === null ? NONE_ID : String(propertyId)"
          fill
          @select="chooseProperty"
        />
      </div>
      <div v-if="propertyId !== null" class="labeled">
        <span class="label">Direction</span>
        <Dropdown :options="DIRECTION_OPTIONS" :selected-id="direction" fill @select="emit('direction', $event)" />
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
</style>
