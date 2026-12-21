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
  The board scrolls horizontally and the cards of each column scroll
  vertically. This matches a horizontal `scrollable` with vertical
  `scrollable`s in the columns in Iced. The column name and "Add card" stay
  outside the scrolling area of the cards, so "Add card" stays visible below
  many cards.
  Edge cases: a list without columns shows only the "Add column" box; a
  column without cards shows only its name and "Add card"; long column and
  card names wrap, also inside a word, instead of widening the column; a right
  click on "Add column", "Add card" or the empty background of a column emits
  nothing.
  Counterpart in the GUI: gui/src/widgets/table.rs.
-->

<script setup>
import Button from './Button.vue';

defineProps({
  /** @type {import('vue').PropType<import('../fixtures/model.js').List>} */
  list: { type: Object, required: true },
});

const emit = defineEmits(['add-column', 'add-card', 'column-menu', 'card-menu']);
</script>

<template>
  <div class="board">
    <div v-for="column in list.columns" :key="column.id" class="column">
      <div class="column-name" @contextmenu.prevent="emit('column-menu', column.id)">{{ column.name }}</div>
      <div v-if="column.cards.length > 0" class="card-list">
        <div
          v-for="card in column.cards"
          :key="card.id"
          class="card"
          @contextmenu.prevent="emit('card-menu', { columnId: column.id, cardId: card.id })"
        >
          <div class="card-name">{{ card.name }}</div>
          <div v-if="card.description !== ''" class="card-description">{{ card.description }}</div>
        </div>
      </div>
      <Button class="add" variant="secondary" fill @click="emit('add-card', column.id)">Add card</Button>
    </div>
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
</style>
