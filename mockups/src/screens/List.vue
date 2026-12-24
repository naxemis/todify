<!--
  List screen: the view of one list. The Sidebar with all lists on the left, and
  on the right the name of the selected list above its kanban board (Table).
  Built on SidebarLayout.
  To the right of the list name are two secondary buttons: "Sort", which opens
  the sort of the list, and "Properties", which opens its properties. Both are
  compact, so they do not make the header taller. While the list is sorted
  (`sort` of the list is not null), "Sort" reads "Sorted ↑" (ascending) or
  "Sorted ↓" (descending). A list without properties has nothing to sort by, so
  it has no "Sort".
  Receives `lists` (all lists, in display order) and `selectedId` (id of the
  selected list, or null). Emits `select` (id of the clicked list), `menu` (id
  of the right-clicked list), `home` and `settings` (no parameter), each
  forwarded from SidebarLayout unchanged. Emits `sort` (no parameter) when
  "Sort" is clicked and `properties` (no parameter) when "Properties" is
  clicked. Emits `add-column` (no parameter),
  `add-card` (id of the column), `column-menu` (id of the right-clicked column)
  and `card-menu` (`{ columnId, cardId }` of the right-clicked card), each
  forwarded from Table unchanged. Also emits `drag-start`
  (`{ kind: 'column', columnId }` or `{ kind: 'card', columnId, cardId }`),
  forwarded from Table unchanged. The screen has no state of its own: the
  parent decides what is selected and what is dragged.
  Receives `drag` (default null, nothing is dragged) and passes it to Table,
  which describes its shape.
  The screen finds the selected list by `selectedId` in `lists`. When nothing is
  selected, or the id matches no list, it shows an empty state: "Select a list
  from the sidebar" (without the read-only label).
  Also receives `readOnly` (Boolean, default false; true when the app runs in
  read-only mode). It adds a "Read-only" label to the right of the list name,
  hides "Sort" and "Properties" and is passed to Table, which hides the add
  buttons. A sorted list stays sorted in read-only mode.
  Scrolling of the board is handled by Table; the header stays in place.
  Edge cases: a long list name stays on one line and is clipped without an
  ellipsis; a list without columns shows only the "Add column" box (from
  Table), and in read-only mode an empty board with no extra text; a column
  without cards shows only its name and "Add card" (from Table), and in
  read-only mode only its name; many cards scroll inside their column only, and
  "Add card" stays visible below them.
  Counterpart in the GUI: gui/src/screens/list.rs.
-->

<script setup>
import { computed } from 'vue';
import SidebarLayout from './SidebarLayout.vue';
import Table from '../widgets/Table.vue';
import Button from '../widgets/Button.vue';

const props = defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List[]>} */
  lists: { type: Array, required: true },
  /** Id of the selected list, or null when nothing is selected. */
  selectedId: { type: Number, default: null },
  /** True when the app runs in read-only mode: shows the "Read-only" label, no add buttons. */
  readOnly: { type: Boolean, default: false },
  /** @type {import('vue').PropType<import('../widgets/Table.vue').Drag | null>} */
  drag: { type: Object, default: null },
});

const emit = defineEmits([
  'select',
  'menu',
  'home',
  'settings',
  'sort',
  'properties',
  'add-column',
  'add-card',
  'column-menu',
  'card-menu',
  'drag-start',
]);

/** The list whose id is `selectedId`, or null when there is none. */
const selectedList = computed(() => props.lists.find((list) => list.id === props.selectedId) ?? null);

/** Label of the sort button; only read while a list is selected. */
const sortLabel = computed(() => {
  const { sort } = selectedList.value;
  if (sort === null) {
    return 'Sort';
  }
  return sort.direction === 'ascending' ? 'Sorted ↑' : 'Sorted ↓';
});
</script>

<template>
  <SidebarLayout
    :lists="lists"
    :selected-id="selectedId"
    @select="emit('select', $event)"
    @menu="emit('menu', $event)"
    @home="emit('home')"
    @settings="emit('settings')"
  >
    <template v-if="selectedList">
      <div class="header">
        <span class="name">{{ selectedList.name }}</span>
        <span v-if="readOnly" class="read-only">Read-only</span>
        <template v-else>
          <Button v-if="selectedList.properties.length > 0" variant="secondary" compact @click="emit('sort')">
            {{ sortLabel }}
          </Button>
          <Button variant="secondary" compact @click="emit('properties')">Properties</Button>
        </template>
      </div>
      <div class="board">
        <Table
          :list="selectedList"
          :read-only="readOnly"
          :drag="drag"
          @add-column="emit('add-column')"
          @add-card="emit('add-card', $event)"
          @column-menu="emit('column-menu', $event)"
          @card-menu="emit('card-menu', $event)"
          @drag-start="emit('drag-start', $event)"
        />
      </div>
    </template>
    <div v-else class="empty">Select a list from the sidebar</div>
  </SidebarLayout>
</template>

<style scoped>
/* Bottom padding is 0: the gap to the board comes from the top padding of Table. */
.header {
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: var(--screen-header-item-gap);
  padding: var(--window-padding) var(--window-padding) 0;
}

.name {
  flex: 1;
  min-width: 0;
  font-size: var(--font-size-screen-title);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text);
  white-space: nowrap;
  overflow: hidden;
}

.read-only {
  flex-shrink: 0;
  white-space: nowrap;
  font-size: var(--font-size-caption);
  font-weight: var(--font-weight-semibold);
  color: var(--color-read-only);
}

/* Table fills its parent, so this wrapper takes the rest of the height. */
.board {
  flex: 1;
  min-height: 0;
  display: flex;
}

.empty {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}
</style>
