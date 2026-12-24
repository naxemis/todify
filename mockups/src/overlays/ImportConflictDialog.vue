<!--
  Import conflict dialog: asks what to do with imported lists that have the
  names of existing lists. It is the Dialog frame with a title, a message and
  three buttons, "Cancel" first, "Replace" next and "Keep both" last (the main
  action comes last).
  Receives `names` (required, the conflicting names, each of them once; an empty
  array is rejected by the validator). With one name the title is "List already
  exists" and the message quotes the name; with more, the title is "Lists
  already exist" and the message gives only the number of names, not of lists,
  because a name may repeat within the file. One answer covers every conflict
  of the imported file. "Cancel" is the secondary variant,
  "Replace" the danger one and "Keep both" the primary one. Holds no state of
  its own.
  Emits `choose` with "cancel", "replace" or "keep-both", passing the frame's
  event on unchanged.
  It is built on Dialog.vue and has no look of its own. It does not import,
  replace or rename anything; the caller decides what each choice means.
  Edge cases: a long name wraps in the message, also without spaces; the three
  buttons must fit in one row, because the frame does not wrap them.
  Counterpart in the GUI: gui/src/overlays/import_conflict.rs.
-->

<script setup>
import { computed } from 'vue';
import Dialog from './Dialog.vue';

const props = defineProps({
  /** @type {import('vue').PropType<string[]>} */
  names: {
    type: Array,
    required: true,
    validator: (value) => value.length > 0,
  },
});

const emit = defineEmits(['choose']);

const single = computed(() => props.names.length === 1);

const title = computed(() => (single.value ? 'List already exists' : 'Lists already exist'));

const message = computed(() =>
  single.value
    ? `“${props.names[0]}” already exists. Replace it with the imported list, or keep both. Replacing cannot be undone.`
    : `${props.names.length} names in the file are already used by your lists. Replace the existing lists, or keep both. Replacing cannot be undone.`,
);

const buttons = [
  { id: 'cancel', label: 'Cancel', variant: 'secondary' },
  { id: 'replace', label: 'Replace', variant: 'danger' },
  { id: 'keep-both', label: 'Keep both', variant: 'primary' },
];
</script>

<template>
  <Dialog :title="title" :buttons="buttons" @choose="emit('choose', $event)">
    {{ message }}
  </Dialog>
</template>
