<!--
  Unsaved changes dialog: asks what to do with unsaved changes before closing.
  It is the Dialog frame with a title, a message and three buttons, "Cancel"
  first, "Quit" next and "Save and close" last (the main action comes last).
  Receives `saveFailed` (default false). When true, the title and the message
  say that the lists could not be saved, otherwise that they are not saved yet,
  and the last button is "Try again" instead of "Save and close". "Cancel" is
  the secondary variant, "Quit" the danger one and the last button the primary
  one. Holds no state of its own.
  Emits `choose` with "cancel", "quit" or "save", passing the frame's event on
  unchanged; "Try again" is "save" too.
  It is built on Dialog.vue and has no look of its own. It does not save or
  close anything; the caller decides what each choice means.
  Edge cases: the three buttons must fit in one row, because the frame does not
  wrap them.
  Counterpart in the GUI: gui/src/overlays/unsaved_changes.rs.
-->

<script setup>
import { computed } from 'vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** True when saving the lists has failed. */
  saveFailed: { type: Boolean, default: false },
});

const emit = defineEmits(['choose']);

const title = computed(() => (props.saveFailed ? 'Could not save lists' : 'Unsaved changes'));

const message = computed(() =>
  props.saveFailed
    ? 'Your changes are still here. Try again, or quit without saving them.'
    : 'Your changes are not saved. If you quit now, they will be lost.',
);

const buttons = computed(() => [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'quit', label: 'Quit', variant: 'danger' },
  { id: 'save', label: props.saveFailed ? 'Try again' : 'Save and close', variant: 'primary' },
]);
</script>

<template>
  <Dialog :title="title" :buttons="buttons" @choose="emit('choose', $event)">
    {{ message }}
  </Dialog>
</template>
