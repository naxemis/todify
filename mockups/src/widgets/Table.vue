<!--
  Table widget: a kanban board of one list. Columns sit side by side, each
  with its name, its cards and an "Add card" button under the last card. A
  card shows its name, its description when it has one, and one line
  `Name: value` for every filled-in property, in the order of the list's
  properties; `Name:` is semibold and the value is not. A checked 'bool'
  property reads `Name: Yes`; an unchecked one has no line.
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
  Also receives `readOnly` (Boolean, default false; true when the app runs in
  read-only mode). It hides "Add card" in every column and "Add column"
  together with its box. The widget still emits the menu and drag events; the
  parent opens no menu and starts no drag in read-only mode.
  Also receives `drag` (a `Drag`, see the typedefs below; default null, nothing
  is dragged). During a drag the board shows the order it will have after the
  release: the dragged column or card itself stands at its destination, dimmed
  by colors only; a dimmed column includes its cards and its "Add card" button.
  `dropIndex` is the final position of the dragged item: the preview is the
  other items with the dragged one inserted at that index. A card dragged to
  another column leaves its own column. With `dropIndex` null (the cursor is
  outside the board; for a card `targetColumnId` is null then too) or out of
  range, the item stays at its original place, dimmed. The widget draws exactly
  what `drag` says and corrects nothing. The add buttons stay visible during a
  drag. The events of a card drawn in another column still name the column that
  holds it in `list`.
  In a sorted list the cards of a column come in display order, not in the order
  of `place`, and the parent gives the `dropIndex` of a card to match the sort.
  In its own column that is where the card already stands, so dragging it there
  changes nothing. In another column it is where the sort will put the card, so
  the preview shows that place at once; the release appends the card to the end
  of the manual order of that column, which shows once the sort is off. Columns
  are dragged as in any list.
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
  column without cards shows only its name and "Add card"; long column names,
  card names and property lines wrap, also inside a word, instead of widening
  the column; a property without a value, or with an option the property does
  not have, gets no line; a right click on "Add column", "Add card" or the
  empty background of a column emits nothing. In read-only mode a list without
  columns shows an empty board, and a column without cards shows only its
  name. A `drag` whose ids match no column
  or card changes nothing, neither the order nor the colors; a card dragged into
  a column without cards stands alone above "Add card".
  Note for the GUI: a property line is one paragraph with two weights, so it
  wraps as one text; in Iced that is `rich_text` with two spans.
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
 * @property {number | null} dropIndex - final position of the column, 0..number of columns - 1; null when the cursor is outside the board
 */

/**
 * A card being dragged.
 *
 * @typedef {Object} CardDrag
 * @property {'card'} kind
 * @property {number} columnId - id of the column the card comes from
 * @property {number} cardId - id of the dragged card, unique within that column
 * @property {number | null} targetColumnId - id of the column under the drop place; null when the cursor is outside the board
 * @property {number | null} dropIndex - final position of the card in the target column: 0..number of its cards - 1 in the card's own column, 0..number of its cards in another one; null together with `targetColumnId`
 */

/** @typedef {ColumnDrag | CardDrag} Drag */

const props = defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List>} */
  list: { type: Object, required: true },
  /** True when the app runs in read-only mode: hides the add buttons. */
  readOnly: { type: Boolean, default: false },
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

/** `drag` when it names a card of this list and a target column of it or none, otherwise null. */
const cardDrag = computed(() => {
  const drag = props.drag;
  if (drag?.kind !== 'card') {
    return null;
  }
  const source = props.list.columns.find((column) => column.id === drag.columnId);
  const hasCard = source?.cards.some((card) => card.id === drag.cardId) ?? false;
  const hasTarget =
    drag.targetColumnId === null ||
    props.list.columns.some((column) => column.id === drag.targetColumnId);
  return hasCard && hasTarget ? drag : null;
});

/**
 * `items`, which do not contain `item`, with `item` inserted at `index`. Null
 * when `index` is null or out of range.
 */
function insertAt(items, item, index) {
  const inRange = Number.isInteger(index) && index >= 0 && index <= items.length;
  return inRange ? items.toSpliced(index, 0, item) : null;
}

/** The columns in the order the board draws them. */
const previewColumns = computed(() => {
  const { columns } = props.list;
  const drag = columnDrag.value;
  if (drag === null) {
    return columns;
  }
  const dragged = columns.find((column) => column.id === drag.columnId);
  const others = columns.filter((column) => column !== dragged);
  return insertAt(others, dragged, drag.dropIndex) ?? columns;
});

/** The dragged card object, or null when no card is dragged. */
const draggedCard = computed(() => {
  const drag = cardDrag.value;
  if (drag === null) {
    return null;
  }
  const source = props.list.columns.find((column) => column.id === drag.columnId);
  return source.cards.find((card) => card.id === drag.cardId);
});

/** Column id to the cards the board draws in that column, in order. */
const previewCards = computed(() => {
  const cards = new Map(props.list.columns.map((column) => [column.id, column.cards]));
  const drag = cardDrag.value;
  if (drag === null || drag.targetColumnId === null) {
    return cards;
  }
  const dragged = draggedCard.value;
  const sourceRest = cards.get(drag.columnId).filter((card) => card !== dragged);
  const targetRest =
    drag.targetColumnId === drag.columnId ? sourceRest : cards.get(drag.targetColumnId);
  const target = insertAt(targetRest, dragged, drag.dropIndex);
  if (target !== null) {
    cards.set(drag.columnId, sourceRest);
    cards.set(drag.targetColumnId, target);
  }
  return cards;
});

/** Name and value of each property line of a card, in the order of the list's properties. */
function propertyLines(card) {
  return props.list.properties.flatMap((property) => {
    const value = card.values.find((entry) => entry.propertyId === property.id)?.value;
    let text = value;
    if (property.kind === 'choice') {
      text = property.options.find((option) => option.id === value)?.name;
    } else if (property.kind === 'bool') {
      text = value === true ? 'Yes' : undefined;
    }
    return text === undefined ? [] : [{ id: property.id, name: property.name, value: text }];
  });
}

/** True for the dragged card; compares objects, because card ids repeat between columns. */
function isDraggedCard(card) {
  return card === draggedCard.value;
}

/** Id of the column that holds `card` in `list`; `column` is the one that draws it. */
function homeColumnId(column, card) {
  return isDraggedCard(card) ? cardDrag.value.columnId : column.id;
}

/** `v-for` key: the card id, except for a card from another column, whose id may be taken here. */
function cardKey(column, card) {
  return homeColumnId(column, card) === column.id ? card.id : 'from-another-column';
}
</script>

<template>
  <div class="board">
    <div
      v-for="column in previewColumns"
      :key="column.id"
      class="column"
      :class="{ source: columnDrag?.columnId === column.id }"
    >
      <div
        class="column-name"
        @mousedown.left="emit('drag-start', { kind: 'column', columnId: column.id })"
        @contextmenu.prevent="emit('column-menu', column.id)"
      >{{ column.name }}</div>
      <div v-if="previewCards.get(column.id).length > 0" class="card-list">
        <div
          v-for="card in previewCards.get(column.id)"
          :key="cardKey(column, card)"
          class="card"
          :class="{ source: isDraggedCard(card) }"
          @mousedown.left="emit('drag-start', { kind: 'card', columnId: homeColumnId(column, card), cardId: card.id })"
          @contextmenu.prevent="emit('card-menu', { columnId: homeColumnId(column, card), cardId: card.id })"
        >
          <div class="card-name">{{ card.name }}</div>
          <div v-if="card.description !== ''" class="card-description">{{ card.description }}</div>
          <div v-for="line in propertyLines(card)" :key="line.id" class="card-property">
            <span class="card-property-name">{{ line.name }}:</span> {{ line.value }}
          </div>
        </div>
      </div>
      <Button v-if="!readOnly" class="add" variant="secondary" fill @click="emit('add-card', column.id)">Add card</Button>
    </div>
    <div v-if="!readOnly" class="column">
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

.card-description,
.card-property {
  overflow-wrap: anywhere;
  font-size: var(--font-size-caption);
  color: var(--color-text-secondary);
}

/* Tells the name from the value, and the line from the description. */
.card-property-name {
  font-weight: var(--font-weight-semibold);
}

/* "Add card" and "Add column": keep their full height when the cards fill the column. */
.add {
  flex-shrink: 0;
}

/* The dragged item: colors only, so its size does not change; `dropIndex` sets its place. */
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
.column.source .card-property,
.column.source .add,
.card.source .card-name,
.card.source .card-description,
.card.source .card-property {
  color: var(--color-drag-source-text);
}
</style>
