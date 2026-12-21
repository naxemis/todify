<!--
  Table widget: a kanban board of one list. Columns sit side by side, each
  with its name, its cards and an "Add card" button under the last card.
  After the last column, where the next column would be, stands an "Add
  column" button in a box shaped like a column (same width, padding, radius
  and background). Both buttons are the shared Button widget (secondary
  variant, `fill`).
  Receives `list` (the list to show). Holds no state of its own. Emits
  `add-column`, without a parameter, when "Add column" is clicked, and
  `add-card` with the id of the column whose "Add card" was clicked. Emits
  `column-menu` with the id of the column whose name was right-clicked, and
  `card-menu` with `{ columnId, cardId }` of the card that was right-clicked,
  anywhere on the card; the browser menu does not open. The widget creates,
  opens and selects nothing itself; the parent decides what a click means.
  Read-only does not hide the add buttons yet; decided with the working mode.
  Also receives `drag` (a `Drag`, see the typedefs below; default null, nothing
  is dragged). The dragged column or card stays where it is, dimmed by colors
  only; a dimmed column includes its cards and its "Add card" button. An empty
  bordered slot shows where the item will land. A column slot is as wide as a
  column and fills the height of the board; a card slot has a fixed height.
  `dropIndex` counts with the dragged item still in its place: the slot stands
  before the column or card at that index, and an index equal to the count means
  after the last one (before "Add column", or above "Add card"). The widget
  draws exactly what `drag` says and corrects nothing, also when the slot is
  right next to the dragged item. The add buttons stay visible during a drag.
  Emits `drag-start` when the left mouse button is pressed on a column name
  (`{ kind: 'column', columnId }`) or anywhere on a card
  (`{ kind: 'card', columnId, cardId }`). A right click only asks for the menu.
  The widget only shows the drag state: the GUI on feat/gui-board-drag reports
  the place under the cursor, moves the item on release, and cancels the drag on
  a release outside the board.
  The board scrolls horizontally and the cards of each column scroll
  vertically. This matches a horizontal `scrollable` with vertical
  `scrollable`s in the columns in Iced. The column name and "Add card" stay
  outside the scrolling area of the cards, so "Add card" stays visible below
  many cards.
  Edge cases: a list without columns shows only the "Add column" box; a
  column without cards shows only its name and "Add card"; long column and
  card names wrap, also inside a word, instead of widening the column; a right
  click on "Add column", "Add card" or the empty background of a column emits
  nothing. A `drag` whose ids match no column or card draws nothing, and a
  `dropIndex` out of range draws no slot; the slot in a column without cards
  stands above "Add card"; dragging does not depend on read-only (decided with
  the working mode).
  Counterpart in the GUI: gui/src/widgets/table.rs.
-->

<script setup>
import { computed } from 'vue';
import Button from './Button.vue';

/**
 * A column being dragged.
 *
 * @typedef {Object} ColumnDrag
 * @property {'column'} kind
 * @property {number} columnId - id of the dragged column
 * @property {number} dropIndex - 0..number of columns; the slot stands before the column at this index in the current order
 */

/**
 * A card being dragged.
 *
 * @typedef {Object} CardDrag
 * @property {'card'} kind
 * @property {number} columnId - id of the column the card comes from
 * @property {number} cardId - id of the dragged card, unique within that column
 * @property {number} targetColumnId - id of the column under the drop place
 * @property {number} dropIndex - 0..number of cards in the target column; the slot stands before the card at this index in the current order
 */

/** @typedef {ColumnDrag | CardDrag} Drag */

const props = defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List>} */
  list: { type: Object, required: true },
  /** @type {import('vue').PropType<Drag | null>} */
  drag: { type: Object, default: null },
});

const emit = defineEmits(['add-column', 'add-card', 'column-menu', 'card-menu', 'drag-start']);

/** `drag` when it names a column of this list, otherwise null. */
const columnDrag = computed(() => {
  const drag = props.drag;
  if (drag?.kind !== 'column') {
    return null;
  }
  return props.list.columns.some((column) => column.id === drag.columnId) ? drag : null;
});

/** `drag` when it names a card and a target column of this list, otherwise null. */
const cardDrag = computed(() => {
  const drag = props.drag;
  if (drag?.kind !== 'card') {
    return null;
  }
  const source = props.list.columns.find((column) => column.id === drag.columnId);
  const hasCard = source?.cards.some((card) => card.id === drag.cardId) ?? false;
  const hasTarget = props.list.columns.some((column) => column.id === drag.targetColumnId);
  return hasCard && hasTarget ? drag : null;
});

/** Index of the card slot in `column`, or null when the column has no slot. */
function cardSlotIndex(column) {
  const drag = cardDrag.value;
  if (drag?.targetColumnId !== column.id) {
    return null;
  }
  return drag.dropIndex >= 0 && drag.dropIndex <= column.cards.length ? drag.dropIndex : null;
}

/** True for the dragged card; card ids repeat between columns. */
function isDraggedCard(column, card) {
  return cardDrag.value?.columnId === column.id && cardDrag.value.cardId === card.id;
}
</script>

<template>
  <div class="board">
    <template v-for="(column, columnIndex) in list.columns" :key="column.id">
      <div v-if="columnDrag?.dropIndex === columnIndex" class="column-slot"></div>
      <div class="column" :class="{ source: columnDrag?.columnId === column.id }">
        <div
          class="column-name"
          @mousedown.left="emit('drag-start', { kind: 'column', columnId: column.id })"
          @contextmenu.prevent="emit('column-menu', column.id)"
        >{{ column.name }}</div>
        <div v-if="column.cards.length > 0 || cardSlotIndex(column) !== null" class="card-list">
          <template v-for="(card, cardIndex) in column.cards" :key="card.id">
            <div v-if="cardSlotIndex(column) === cardIndex" class="card-slot"></div>
            <div
              class="card"
              :class="{ source: isDraggedCard(column, card) }"
              @mousedown.left="emit('drag-start', { kind: 'card', columnId: column.id, cardId: card.id })"
              @contextmenu.prevent="emit('card-menu', { columnId: column.id, cardId: card.id })"
            >
              <div class="card-name">{{ card.name }}</div>
              <div v-if="card.description !== ''" class="card-description">{{ card.description }}</div>
            </div>
          </template>
          <div v-if="cardSlotIndex(column) === column.cards.length" class="card-slot"></div>
        </div>
        <Button class="add" variant="secondary" fill @click="emit('add-card', column.id)">Add card</Button>
      </div>
    </template>
    <div v-if="columnDrag?.dropIndex === list.columns.length" class="column-slot"></div>
    <div class="column">
      <Button class="add" variant="secondary" fill @click="emit('add-column')">Add column</Button>
    </div>
  </div>
</template>

<style scoped>
.board {
  box-sizing: border-box;
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: var(--board-column-gap);
  padding: var(--window-padding);
  overflow-x: auto;
  overflow-y: hidden;
  background: var(--color-window);
}

.column {
  box-sizing: border-box;
  flex-shrink: 0;
  width: var(--board-column-width);
  max-height: 100%;
  display: flex;
  flex-direction: column;
  gap: var(--card-gap);
  padding: var(--board-column-padding);
  border-radius: var(--board-column-radius);
  background: var(--color-panel);
}

.column-name {
  overflow-wrap: anywhere;
  font-size: var(--font-size-caption);
  font-weight: var(--font-weight-semibold);
  color: var(--color-text-secondary);
}

/* The only scrolling part of a column; min-height lets it shrink below its content. */
.card-list {
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: var(--card-gap);
  overflow-y: auto;
  overflow-x: hidden;
}

.card {
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  gap: var(--card-text-gap);
  padding: var(--card-padding-y) var(--card-padding-x);
  border-radius: var(--card-radius);
  background: var(--color-card);
}

.card-name {
  overflow-wrap: anywhere;
  font-size: var(--font-size-body);
  color: var(--color-text);
}

.card-description {
  overflow-wrap: anywhere;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}

/* "Add card" and "Add column": keep their full height when the cards fill the column. */
.add {
  flex-shrink: 0;
}

/* The dragged item: colors only, so its size and place do not change. */
.column.source {
  background: var(--color-drag-source-column);
}

.column.source .card,
.card.source {
  background: var(--color-drag-source-card);
}

/* "Add card" of a dragged column also stays dimmed on hover. */
.column.source .column-name,
.column.source .card-name,
.column.source .card-description,
.column.source .add,
.card.source .card-name,
.card.source .card-description {
  color: var(--color-drag-source-text);
}

/* The empty slots where the dragged item will land. */
.column-slot,
.card-slot {
  box-sizing: border-box;
  flex-shrink: 0;
  border: var(--border-width) solid var(--color-border);
}

/* Counterpart of height(Length::Fill) in Iced. */
.column-slot {
  align-self: stretch;
  width: var(--board-column-width);
  border-radius: var(--board-column-radius);
}

.card-slot {
  height: var(--drop-slot-card-height);
  border-radius: var(--card-radius);
}
</style>
