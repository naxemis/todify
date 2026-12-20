<!--
  Context menu: a short column of actions, opened with a right click, for
  example "Rename" and "Delete" on a list row of the Sidebar.
  Receives `items` (required, in display order): `{ id, label, danger }`
  objects, where `danger` is optional and marks a destructive action. Holds no
  state of its own and does not know what it controls. Emits `choose` with the
  `id` of the clicked item and nothing else; the parent decides what it means
  and when the menu closes.
  The menu draws only its own frame: the position on the screen belongs to the
  overlay layer, not to the menu.
  The frame has the same border and shadow as the Toast. The item under the
  cursor has the `--color-row-selected` background, like a Dropdown option. A
  dangerous item has its text in `--color-danger-button-text`, the others in
  `--color-text`.
  Edge cases: a long label stays on one line and is clipped without an
  ellipsis; the menu never scrolls.
  Counterpart in the GUI: gui/src/overlays/context_menu.rs.
-->

<script setup>
defineProps({
  /** @type {import('vue').PropType<{ id: string, label: string, danger?: boolean }[]>} */
  items: { type: Array, required: true },
});

const emit = defineEmits(['choose']);
</script>

<template>
  <div class="menu">
    <div
      v-for="item in items"
      :key="item.id"
      class="item"
      :class="{ danger: item.danger }"
      @click="emit('choose', item.id)"
    >
      <span class="label">{{ item.label }}</span>
    </div>
  </div>
</template>

<style scoped>
.menu {
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  width: var(--context-menu-width);
  padding: var(--context-menu-padding);
  background: var(--color-panel);
  border: var(--border-width) solid var(--color-border);
  border-radius: var(--context-menu-radius);
  box-shadow: 0 var(--overlay-shadow-offset-y) var(--overlay-shadow-blur) var(--color-shadow);
}

.item {
  box-sizing: border-box;
  flex-shrink: 0;
  display: flex;
  flex-direction: row;
  align-items: center;
  height: var(--row-height);
  padding: 0 var(--row-padding-x);
  border-radius: var(--row-radius);
  background: transparent;
  color: var(--color-text);
  cursor: pointer;
}

.item:hover {
  background: var(--color-row-selected);
}

.item.danger {
  color: var(--color-danger-button-text);
}

.label {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  font-size: var(--font-size-body);
}
</style>
