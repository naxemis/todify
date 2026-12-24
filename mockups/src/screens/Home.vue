<!--
  Home screen: shown when no list is selected. Built on SidebarLayout; the
  content is a header ("Lists" and the buttons "Import", "Export all" and "New
  list") above a centered hint that tells the user to pick a list in the
  sidebar, with a summary of all lists under it (for example
  "4 lists · 9 columns · 11 cards"). The lists themselves are only in the
  sidebar. While there are lists, a second line under the summary says
  "Right-click a list for options".
  Receives `lists` (all lists, in display order) and `readOnly` (Boolean,
  default false; true when the app runs in read-only mode). Holds no state of
  its own.
  Emits `select` (id of the clicked sidebar item), `menu` (id of the
  right-clicked list), `home` and `settings` (no parameter), each forwarded
  from SidebarLayout unchanged. Emits `create` (no parameter) when "New list"
  or "Create your first list" is clicked, `import` (no parameter) when "Import"
  is clicked and `export-all` (no parameter) when "Export all" is clicked. The
  screen creates, renames, deletes, imports and exports nothing itself; the
  parent decides. Naming a list happens in the list name dialog, not here.
  Nothing is selected in the sidebar, because Home is not a list.
  Nothing scrolls on this screen; the lists scroll in the sidebar.
  Edge cases: with no lists the header has no buttons, and the empty state
  "No lists yet" with a "Create your first list" button and an "Import" button
  under it replaces the hint. In read-only mode the header has no "Import" and
  no "New list", only "Export all" (while there are lists) and a "Read-only"
  label (also with no lists), and the empty state has no buttons. The
  right-click line stays in read-only mode, because the list menu still has
  "Export" there. One list, column or card uses the singular ("1 list",
  "1 column", "1 card"), and zero is plural ("0 columns").
  Counterpart in the GUI: gui/src/screens/home.rs.
-->

<script setup>
import Button from '../widgets/Button.vue';
import SidebarLayout from './SidebarLayout.vue';

defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List[]>} */
  lists: { type: Array, required: true },
  /** True when the app runs in read-only mode: no list creation and no import. */
  readOnly: { type: Boolean, default: false },
});

const emit = defineEmits([
  'select',
  'create',
  'import',
  'export-all',
  'menu',
  'home',
  'settings',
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
        <template v-if="lists.length > 0">
          <Button v-if="!readOnly" variant="secondary" @click="emit('import')">Import</Button>
          <Button variant="secondary" @click="emit('export-all')">Export all</Button>
          <Button v-if="!readOnly" variant="primary" @click="emit('create')">New list</Button>
        </template>
        <span v-if="readOnly" class="read-only">Read-only</span>
      </div>
      <div v-if="lists.length > 0" class="empty">
        <span class="hint">Select a list in the sidebar to start working</span>
        <span class="empty-text">{{ summary(lists) }}</span>
        <span class="empty-text">Right-click a list for options</span>
      </div>
      <div v-else class="empty">
        <span class="empty-text">No lists yet</span>
        <template v-if="!readOnly">
          <Button variant="primary" @click="emit('create')">Create your first list</Button>
          <Button variant="secondary" @click="emit('import')">Import</Button>
        </template>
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

/* Centered block under the header: the hint with the summary or the empty state. */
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
</style>
