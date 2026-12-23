<!--
  Properties dialog: the properties of one list. It is the Dialog frame with the
  title "Properties", one row per property (name, type, "Edit" and "×"), an
  "Add property" button under the last row and a "Close" button.
  Receives `properties` (required, in display order; the `Property` typedef of
  `../fixtures/model.js`). Holds no state of its own. Emits `add` (no
  parameter), `edit` and `delete` (the id of the property in that row) and
  `close` (no parameter). "×" only asks to delete; the parent confirms.
  It is built on Dialog.vue. The three row and add buttons are the shared Button
  widget (secondary variant; "Add property" also `fill`).
  Edge cases: without properties the text "This list has no properties yet"
  stands where the rows would be, above "Add property". A long name wraps, also
  inside a word; the type and the buttons keep their width. Many properties
  scroll together with "Add property", while the title and "Close" stay (the
  Dialog frame does that).
  Counterpart in the GUI: gui/src/overlays/properties.rs (added on
  feat/card-properties).
-->

<script setup>
import Button from '../widgets/Button.vue';
import Dialog from './Dialog.vue';
import { KIND_LABELS } from './PropertyFormDialog.vue';

defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').Property[]>} */
  properties: { type: Array, required: true },
});

const emit = defineEmits(['add', 'edit', 'delete', 'close']);

const BUTTONS = [{ id: 'close', label: 'Close', variant: 'secondary' }];
</script>

<template>
  <Dialog title="Properties" :buttons="BUTTONS" @choose="emit('close')">
    <div class="rows">
      <div v-if="properties.length === 0" class="empty">This list has no properties yet</div>
      <div v-for="property in properties" :key="property.id" class="row">
        <span class="name">{{ property.name }}</span>
        <span class="kind">{{ KIND_LABELS[property.kind] }}</span>
        <Button variant="secondary" @click="emit('edit', property.id)">Edit</Button>
        <Button variant="secondary" @click="emit('delete', property.id)">×</Button>
      </div>
      <Button variant="secondary" fill @click="emit('add')">Add property</Button>
    </div>
  </Dialog>
</template>

<style scoped>
.rows {
  display: flex;
  flex-direction: column;
  gap: var(--dialog-gap);
}

.row {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--button-gap);
}

.name {
  flex: 1;
  min-width: 0;
}

.kind {
  flex-shrink: 0;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}

.empty {
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}
</style>
