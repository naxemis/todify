<!--
  Home screen: shown when no list is selected. Built on SidebarLayout; the
  content is a header ("Lists" and a "New list" button) above a centered hint
  that tells the user to pick a list in the sidebar, with a summary of all
  lists under it (for example "4 lists · 9 columns · 11 cards"). The lists themselves are
  only in the sidebar. While there are lists, a second line under the summary
  says "Right-click a list for options".
  The same place holds the form that names a new list or renames one: a title
  ("New list" or "Rename list"), a text field with the placeholder "List name"
  and a right-aligned row with "Cancel" and "Create" or "Rename".
  Receives `lists` (all lists, in display order), `readOnly` (Boolean, default
  false; true when the app runs in read-only mode) and `form` (null by default,
  or `{ mode: 'create' | 'rename', name }`, where `name` is the text in the
  field). Holds no state of its own.
  Emits `select` (id of the clicked sidebar item), `menu` (id of the
  right-clicked list), `home` and `settings` (no parameter), each forwarded
  from SidebarLayout unchanged. Emits `create` (no parameter) when "New list"
  or "Create your first list" is clicked. From the form it emits `name` (the
  whole text of the field, on every change), `submit` (no parameter; "Create",
  "Rename" or Enter in the field) and `cancel` (no parameter). The screen
  creates, renames and deletes nothing itself; the parent decides.
  Nothing is selected in the sidebar, because Home is not a list.
  Nothing scrolls on this screen; the lists scroll in the sidebar.
  Edge cases: no lists hides "New list" from the header and shows the empty
  state "No lists yet" with a "Create your first list" button instead of the
  hint. A form replaces the centered block, also when there are no lists, and
  removes "New list" from the header. The screen does not check the name and
  never disables a button: the app rejects an empty name. In read-only mode the
  header shows a "Read-only" label instead of "New list", and the empty state
  has no button. One list, column or card uses the singular ("1 list",
  "1 column", "1 card"), and zero is plural ("0 columns").
  Counterpart in the GUI: gui/src/screens/home.rs.
-->

<script setup>
import Button from '../widgets/Button.vue';
import SidebarLayout from './SidebarLayout.vue';

defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List[]>} */
  lists: { type: Array, required: true },
  /** True when the app runs in read-only mode: no list creation. */
  readOnly: { type: Boolean, default: false },
  /** @type {import('vue').PropType<{ mode: 'create' | 'rename', name: string } | null>} */
  form: { type: Object, default: null },
});

const emit = defineEmits([
  'select',
  'create',
  'menu',
  'home',
  'settings',
  'name',
  'submit',
  'cancel',
]);

/** "<n> <singular>" for 1, "<n> <plural>" otherwise (0 is plural). */
function count(n, singular, plural) {
  return `${n} ${n === 1 ? singular : plural}`;
}

/** "<n> list(s) · <m> column(s) · <k> card(s)" for all lists. */
function summary(lists) {
  const columns = lists.reduce((total, list) => total + list.columns.length, 0);
  const cards = lists.reduce(
    (total, list) => total + list.columns.reduce((sum, column) => sum + column.cards.length, 0),
    0,
  );
  return [
    count(lists.length, 'list', 'lists'),
    count(columns, 'column', 'columns'),
    count(cards, 'card', 'cards'),
  ].join(' · ');
}
</script>

<template>
  <SidebarLayout
    :lists="lists"
    :selected-id="null"
    @select="emit('select', $event)"
    @menu="emit('menu', $event)"
    @home="emit('home')"
    @settings="emit('settings')"
  >
    <div class="content">
      <div class="header">
        <span class="title">Lists</span>
        <span v-if="readOnly" class="read-only">Read-only</span>
        <Button v-else-if="!form && lists.length > 0" variant="primary" @click="emit('create')">
          New list
        </Button>
      </div>
      <div v-if="form" class="empty">
        <div class="form">
          <span class="form-title">{{ form.mode === 'rename' ? 'Rename list' : 'New list' }}</span>
          <input
            class="field"
            type="text"
            placeholder="List name"
            :value="form.name"
            @input="emit('name', $event.target.value)"
            @keydown.enter="emit('submit')"
          />
          <div class="form-buttons">
            <Button variant="secondary" @click="emit('cancel')">Cancel</Button>
            <Button variant="primary" @click="emit('submit')">
              {{ form.mode === 'rename' ? 'Rename' : 'Create' }}
            </Button>
          </div>
        </div>
      </div>
      <div v-else-if="lists.length > 0" class="empty">
        <span class="hint">Select a list in the sidebar to start working</span>
        <span class="empty-text">{{ summary(lists) }}</span>
        <span class="empty-text">Right-click a list for options</span>
      </div>
      <div v-else class="empty">
        <span class="empty-text">No lists yet</span>
        <Button v-if="!readOnly" variant="primary" @click="emit('create')">Create your first list</Button>
      </div>
    </div>
  </SidebarLayout>
</template>

<style scoped>
/* min-height lets the rows area shrink below its content and scroll. */
.content {
  box-sizing: border-box;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: var(--screen-header-gap);
  padding: var(--window-padding);
}

.header {
  flex-shrink: 0;
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--screen-header-item-gap);
}

.title {
  flex: 1;
  font-size: var(--font-size-screen-title);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text);
}

.read-only {
  flex-shrink: 0;
  white-space: nowrap;
  font-size: var(--font-size-caption);
  font-weight: var(--font-weight-semibold);
  color: var(--color-read-only);
}

/* Centered block under the header: the hint with the summary, the empty state or the form. */
.empty {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: var(--empty-state-gap);
}

.hint {
  font-size: var(--font-size-body);
  color: var(--color-text);
}

.empty-text {
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}

.form {
  display: flex;
  flex-direction: column;
  gap: var(--empty-state-gap);
  width: var(--list-form-width);
}

.form-title {
  font-size: var(--font-size-body);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text);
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

.field:focus {
  border-color: var(--color-text);
}

/* Some browsers fade the placeholder; Iced draws it in the given color. */
.field::placeholder {
  color: var(--color-text-secondary);
  opacity: 1;
}

.form-buttons {
  display: flex;
  flex-direction: row;
  justify-content: flex-end;
  gap: var(--button-gap);
}
</style>
