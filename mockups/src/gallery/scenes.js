/**
 * The single source of truth for the scene gallery. A scene is one screen in one
 * state, optionally with an overlay (a dialog, a toast or a menu) on top of it. This
 * file holds the `Scene` and `SceneOverlay` typedefs, the helper that builds
 * the event handlers, one small builder per screen, and the `scenes` array in
 * display order, including the scenes with an overlay on top. The
 * texts of the overlays live here, because the overlay components only render
 * what they receive.
 *
 * It holds data only: no templates, no styles, no state. The frame component
 * that renders a scene, the scene list, and the URL hash handling are not here.
 * Fixture data comes only from `../fixtures/index.js`.
 *
 * The gallery frame and the scene list import this file.
 */

import Welcome from '../screens/Welcome.vue';
import Home from '../screens/Home.vue';
import List from '../screens/List.vue';
import Settings from '../screens/Settings.vue';
import CardFormDialog from '../overlays/CardFormDialog.vue';
import ColumnNameDialog from '../overlays/ColumnNameDialog.vue';
import ConfirmDialog from '../overlays/ConfirmDialog.vue';
import ErrorDialog from '../overlays/ErrorDialog.vue';
import ImportConflictDialog from '../overlays/ImportConflictDialog.vue';
import ListNameDialog from '../overlays/ListNameDialog.vue';
import PropertiesDialog from '../overlays/PropertiesDialog.vue';
import PropertyFormDialog from '../overlays/PropertyFormDialog.vue';
import SortDialog from '../overlays/SortDialog.vue';
import UnsavedChangesDialog from '../overlays/UnsavedChangesDialog.vue';
import Toast from '../overlays/Toast.vue';
import ContextMenu from '../overlays/ContextMenu.vue';
import {
  typicalLists,
  propertyLists,
  sortedLists,
  noLists,
  emptyList,
  noCards,
  longNames,
  longPropertyNames,
  manyLists,
  manyCards,
  themes,
} from '../fixtures/index.js';

/**
 * An overlay shown on top of a screen.
 *
 * @typedef {Object} SceneOverlay
 * @property {'dialog' | 'toast' | 'menu'} kind - decides the layer: a dialog is centered on a dimmed backdrop, a toast sits in the bottom right corner with no backdrop, a menu sits at `position` with no backdrop
 * @property {{ x: number, y: number }} [position] - only for a menu: its top left corner, in pixels from the top left corner of the frame
 * @property {import('vue').Component} component - the overlay to render
 * @property {Object} props - props passed to the overlay
 * @property {Object<string, Function>} events - emit name to handler, bound with v-on
 */

/**
 * One screen in one state.
 *
 * @typedef {Object} Scene
 * @property {string} id - stable kebab-case name; it goes into the URL hash, so it must never change
 * @property {string} label - caption in the scene list
 * @property {import('vue').Component} screen - the screen to render
 * @property {Object} props - props passed to the screen
 * @property {Object<string, Function>} events - emit name to handler, bound with v-on
 * @property {SceneOverlay} [overlay] - optional overlay on top of the screen
 */

/**
 * Builds an event map for v-on from a list of emit names. Every handler logs
 * the event name and its payload. Scenes never change state on a click.
 *
 * @param {string[]} names - emit names of a screen or an overlay
 * @returns {Object<string, Function>}
 */
function logEvents(names) {
  return Object.fromEntries(
    names.map((name) => [name, (payload) => console.log(name, payload)]),
  );
}

// Shared by the Settings scenes. The long path has no spaces, so it cannot wrap.
const DATA_DIR = '/home/user/.local/share/todify/';
const DATA_PATH = `${DATA_DIR}lists.json`;
const LONG_DATA_PATH = `${DATA_DIR}${'NoSpacesAnywhere'.repeat(5)}/lists.json`;
const APP_VERSION = '1.0.0';

// Taller than the description field, with one long word that has no spaces.
const LONG_CARD_DESCRIPTION = [
  'Compare the prices in both shops before buying.',
  `The product code is ${'NoSpacesAnywhere'.repeat(5)}.`,
  'Take the unsweetened one, and check the date on the carton.',
  'If the shelf is empty, ask at the counter whether a delivery is expected later in the week.',
  'Soy milk is fine as a replacement, but only for the coffee, not for the pancakes on Sunday.',
].join('\n');

// No fixture has an empty column next to a column with cards, so this set is
// derived: the first list with the cards of its second column left out.
const emptyTargetColumn = [
  {
    ...typicalLists[0],
    columns: typicalLists[0].columns.map((column, index) =>
      index === 1 ? { ...column, cards: [] } : column,
    ),
  },
  ...typicalLists.slice(1),
];

// No fixture has more properties than fit in the dialog, so this set is derived:
// the properties of the typical list twice.
const manyProperties = [...propertyLists[0].properties, ...propertyLists[0].properties].map(
  (property, index) => ({
    ...property,
    id: index,
    name: index < propertyLists[0].properties.length ? property.name : `${property.name} 2`,
  }),
);

// A checked and an unchecked box next to each other, one with a name that
// wraps. The typical list has only one checkbox, far down in the dialog.
const checkboxList = {
  ...propertyLists[0],
  properties: [
    propertyLists[0].properties.find((property) => property.kind === 'bool'),
    { ...longPropertyNames[0].properties[0], kind: 'bool' },
  ].map((property, index) => ({ ...property, id: index })),
};

// No fixture has a sorted list with a long name. Sorting "Product launch" by
// "Deadline" descending gives its manual order, so the cards stay as they are.
const sortedLongName = [
  {
    ...propertyLists[0],
    name: longNames[0].name,
    sort: {
      propertyId: propertyLists[0].properties.find((property) => property.name === 'Deadline').id,
      direction: 'descending',
    },
  },
  ...propertyLists.slice(1),
];

/**
 * Builds the `drag` prop for a dragged column of the first list of a set.
 *
 * @param {ReadonlyArray<import('../fixtures/model.js').List>} lists - fixture set shown by the scene
 * @param {number} from - index of the dragged column
 * @param {number} dropIndex - final position of the column
 * @returns {import('../widgets/Table.vue').ColumnDrag}
 */
function columnDrag(lists, from, dropIndex) {
  return { kind: 'column', columnId: lists[0].columns[from].id, dropIndex };
}

/**
 * Builds the `drag` prop for the first card of the first column of the first
 * list of a set.
 *
 * @param {ReadonlyArray<import('../fixtures/model.js').List>} lists - fixture set shown by the scene
 * @param {number | null} to - index of the target column; null when the cursor is outside the board
 * @param {number | null} dropIndex - final position of the card in the target column; null together with `to`
 * @returns {import('../widgets/Table.vue').CardDrag}
 */
function firstCardDrag(lists, to, dropIndex) {
  const source = lists[0].columns[0];
  return {
    kind: 'card',
    columnId: source.id,
    cardId: source.cards[0].id,
    targetColumnId: to === null ? null : lists[0].columns[to].id,
    dropIndex,
  };
}

/**
 * Builds a ConfirmDialog overlay.
 *
 * @param {Object} props - props of ConfirmDialog
 * @returns {Readonly<SceneOverlay>}
 */
function confirmOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: ConfirmDialog,
    props,
    events: logEvents(['choose']),
  });
}

/**
 * Builds an ErrorDialog overlay.
 *
 * @param {Object} props - props of ErrorDialog
 * @returns {Readonly<SceneOverlay>}
 */
function errorOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: ErrorDialog,
    props,
    events: logEvents(['choose', 'toggle-detail']),
  });
}

/**
 * Builds an UnsavedChangesDialog overlay.
 *
 * @param {Object} props - props of UnsavedChangesDialog
 * @returns {Readonly<SceneOverlay>}
 */
function unsavedChangesOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: UnsavedChangesDialog,
    props,
    events: logEvents(['choose']),
  });
}

/**
 * Builds an ImportConflictDialog overlay.
 *
 * @param {string[]} names - names of the imported lists that already exist
 * @returns {Readonly<SceneOverlay>}
 */
function importConflictOverlay(names) {
  return Object.freeze({
    kind: 'dialog',
    component: ImportConflictDialog,
    props: { names },
    events: logEvents(['choose']),
  });
}

/**
 * Builds a ListNameDialog overlay.
 *
 * @param {Object} props - props of ListNameDialog
 * @returns {Readonly<SceneOverlay>}
 */
function listNameOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: ListNameDialog,
    props,
    events: logEvents(['name', 'submit', 'cancel']),
  });
}

/**
 * Builds a ColumnNameDialog overlay.
 *
 * @param {Object} props - props of ColumnNameDialog
 * @returns {Readonly<SceneOverlay>}
 */
function columnNameOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: ColumnNameDialog,
    props,
    events: logEvents(['name', 'submit', 'cancel']),
  });
}

/**
 * Builds a CardFormDialog overlay.
 *
 * @param {Object} props - props of CardFormDialog
 * @returns {Readonly<SceneOverlay>}
 */
function cardFormOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: CardFormDialog,
    props,
    events: logEvents(['name', 'description', 'property', 'submit', 'cancel']),
  });
}

/**
 * Builds a PropertiesDialog overlay.
 *
 * @param {ReadonlyArray<import('../fixtures/model.js').Property>} properties
 * @returns {Readonly<SceneOverlay>}
 */
function propertiesOverlay(properties) {
  return Object.freeze({
    kind: 'dialog',
    component: PropertiesDialog,
    props: { properties },
    events: logEvents(['add', 'edit', 'delete', 'close']),
  });
}

/**
 * Builds a PropertyFormDialog overlay.
 *
 * @param {Object} props - props of PropertyFormDialog
 * @returns {Readonly<SceneOverlay>}
 */
function propertyFormOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: PropertyFormDialog,
    props,
    events: logEvents([
      'name',
      'kind',
      'add-option',
      'option-name',
      'move-option',
      'remove-option',
      'submit',
      'cancel',
    ]),
  });
}

/**
 * Builds a SortDialog overlay.
 *
 * @param {Object} props - props of SortDialog
 * @returns {Readonly<SceneOverlay>}
 */
function sortOverlay(props) {
  return Object.freeze({
    kind: 'dialog',
    component: SortDialog,
    props,
    events: logEvents(['property', 'direction', 'submit', 'cancel']),
  });
}

/**
 * Builds a Toast overlay.
 *
 * @param {Object} props - props of Toast
 * @returns {Readonly<SceneOverlay>}
 */
function toastOverlay(props) {
  return Object.freeze({
    kind: 'toast',
    component: Toast,
    props,
    events: logEvents(['dismiss', 'toggle-detail']),
  });
}

/**
 * Builds a ContextMenu overlay.
 *
 * @param {Object} props - props of ContextMenu
 * @param {{ x: number, y: number }} position - top left corner in the frame
 * @returns {Readonly<SceneOverlay>}
 */
function menuOverlay(props, position) {
  return Object.freeze({
    kind: 'menu',
    component: ContextMenu,
    props,
    position,
    events: logEvents(['choose']),
  });
}

// Texts of the overlays used by the scenes below.
function deleteMessage(name) {
  return `“${name}” and all its cards will be deleted. This cannot be undone.`;
}

function deleteConfirm(name) {
  return confirmOverlay({
    title: 'Delete list?',
    message: deleteMessage(name),
    confirmLabel: 'Delete',
    danger: true,
  });
}

function deleteColumnConfirm(name) {
  return confirmOverlay({
    title: 'Delete column?',
    message: deleteMessage(name),
    confirmLabel: 'Delete',
    danger: true,
  });
}

function createColumn() {
  return columnNameOverlay({ mode: 'create', name: '' });
}

function renameColumn(name) {
  return columnNameOverlay({ mode: 'rename', name });
}

function deleteCardConfirm(name) {
  return confirmOverlay({
    title: 'Delete card?',
    message: `“${name}” will be deleted. This cannot be undone.`,
    confirmLabel: 'Delete',
    danger: true,
  });
}

function createCard() {
  return cardFormOverlay({ mode: 'create', name: '', description: '' });
}

function editCard(card) {
  return cardFormOverlay({ mode: 'edit', name: card.name, description: card.description });
}

/**
 * The card form of a list with properties.
 *
 * @param {import('../fixtures/model.js').List} list - gives the properties
 * @param {import('../fixtures/model.js').Card | null} card - null for a new card
 * @param {Object} [changes] - props that replace the ones taken from the card
 * @returns {Readonly<SceneOverlay>}
 */
function propertyCardForm(list, card, changes = {}) {
  return cardFormOverlay({
    mode: card === null ? 'create' : 'edit',
    name: card?.name ?? '',
    description: card?.description ?? '',
    properties: list.properties,
    values: Object.fromEntries((card?.values ?? []).map((v) => [v.propertyId, v.value])),
    ...changes,
  });
}

// The "Status" property of the typical list, the only 'choice' one.
const choiceProperty = propertyLists[0].properties.find((property) => property.kind === 'choice');

/**
 * The edit form of `choiceProperty`.
 *
 * @param {Object} [changes] - props that replace the ones taken from the property
 * @returns {Readonly<SceneOverlay>}
 */
function editChoice(changes = {}) {
  return propertyFormOverlay({
    mode: 'edit',
    name: choiceProperty.name,
    kind: choiceProperty.kind,
    options: choiceProperty.options,
    ...changes,
  });
}

const deletePropertyConfirm = confirmOverlay({
  title: 'Delete property?',
  message: '“Deadline” and its values on all cards will be deleted. This cannot be undone.',
  confirmLabel: 'Delete',
  danger: true,
});

// Three cards of the typical list use "Blocked" or "Waiting for review".
const deleteOptionsConfirm = confirmOverlay({
  title: 'Delete options?',
  message: '3 cards use the deleted options and will lose their value. This cannot be undone.',
  confirmLabel: 'Delete',
  danger: true,
});

function createList() {
  return listNameOverlay({ mode: 'create', name: '' });
}

function renameList(name) {
  return listNameOverlay({ mode: 'rename', name });
}

// The buttons shared by the load errors and the data folder error.
const STARTUP_ERROR_BUTTONS = [
  { id: 'quit', label: 'Quit', variant: 'secondary' },
  { id: 'retry', label: 'Retry', variant: 'primary' },
];

// A damaged file or an unsupported format. A read error has no "Work anyway"
// and uses loadErrorMvp.
const loadErrorWorkAnyway = errorOverlay({
  title: 'Could not load lists',
  message:
    'The lists file is damaged or has an unsupported format. Retry, quit and leave the file unchanged, or work anyway with empty lists. The next save will keep a copy of the file and overwrite it.',
  detail: `${DATA_PATH}: expected value at line 1 column 1`,
  buttons: [
    ...STARTUP_ERROR_BUTTONS,
    { id: 'work_anyway', label: 'Work anyway', variant: 'danger' },
  ],
});

const loadErrorMvp = errorOverlay({
  title: 'Could not load lists',
  message:
    'The lists file is damaged or cannot be read. Retry, or quit and leave the file unchanged.',
  detail: `${DATA_PATH}: Permission denied (os error 13)`,
  buttons: STARTUP_ERROR_BUTTONS,
});

const loadErrorMvpLongPath = errorOverlay({
  ...loadErrorMvp.props,
  detail: `${LONG_DATA_PATH}: Permission denied (os error 13)`,
  detailExpanded: true,
});

const dataFolderError = errorOverlay({
  title: 'Could not open the data folder',
  message: 'Todify cannot open or create the folder for its files. Retry, or quit.',
  detail: `${DATA_DIR}: Permission denied (os error 13)`,
  buttons: STARTUP_ERROR_BUTTONS,
});

const lockError = errorOverlay({
  title: 'Todify is already running',
  message:
    'Another Todify window is using your lists. Close it and retry, open the lists read-only, or quit.',
  detail: `${DATA_DIR}todify.lock: locked by another instance`,
  buttons: [
    { id: 'quit', label: 'Quit', variant: 'secondary' },
    { id: 'read_only', label: 'Read-only', variant: 'secondary' },
    { id: 'retry', label: 'Retry', variant: 'primary' },
  ],
});

const SAVE_ERROR_MESSAGE =
  'Your changes are still here. Retry now, or dismiss and keep working; the next save will try again.';
const SAVE_ERROR_BUTTONS = [
  { id: 'dismiss', label: 'Dismiss', variant: 'secondary' },
  { id: 'retry', label: 'Retry', variant: 'primary' },
];

const saveError = errorOverlay({
  title: 'Could not save lists',
  message: SAVE_ERROR_MESSAGE,
  detail: 'Permission denied (os error 13)',
  buttons: SAVE_ERROR_BUTTONS,
});

const saveErrorExpanded = errorOverlay({ ...saveError.props, detailExpanded: true });

const saveErrorNoDetail = errorOverlay({
  title: 'Could not save lists',
  message: SAVE_ERROR_MESSAGE,
  buttons: SAVE_ERROR_BUTTONS,
});

// Shared by the export and the import error: there is nothing to retry from the dialog.
const DISMISS_BUTTONS = [{ id: 'dismiss', label: 'Dismiss', variant: 'secondary' }];

const exportError = errorOverlay({
  title: 'Could not export lists',
  message: 'Nothing was exported. Check the folder and try again.',
  detail: '/home/user/Documents/todify-lists.json: Permission denied (os error 13)',
  buttons: DISMISS_BUTTONS,
});

const exportErrorExpanded = errorOverlay({ ...exportError.props, detailExpanded: true });

const importError = errorOverlay({
  title: 'Could not import lists',
  message: 'Nothing was imported, and your lists have not changed.',
  detail: '/home/user/Downloads/todify-lists.json: expected value at line 1 column 1',
  buttons: DISMISS_BUTTONS,
});

const importErrorExpanded = errorOverlay({ ...importError.props, detailExpanded: true });

// Placed as if the first list row of the sidebar was right-clicked.
const LIST_MENU_POSITION = { x: 96, y: 64 };

const listMenu = menuOverlay(
  {
    items: [
      { id: 'rename', label: 'Rename' },
      { id: 'export', label: 'Export' },
      { id: 'delete', label: 'Delete', danger: true },
    ],
  },
  LIST_MENU_POSITION,
);

// Read-only mode allows no change, so only the export is left.
const readOnlyListMenu = menuOverlay(
  { items: [{ id: 'export', label: 'Export' }] },
  LIST_MENU_POSITION,
);

// Placed as if the name of the first board column was right-clicked. The name
// starts at x = 204 (--sidebar-width 180 + --window-padding 16 +
// --board-column-padding 8) and y = 66 (header: --window-padding 16 + title
// line 26; --window-padding 16 of the board; --board-column-padding 8). The
// point is 12px right of and 6px below that corner.
const columnMenu = menuOverlay(
  {
    items: [
      { id: 'rename', label: 'Rename' },
      { id: 'delete', label: 'Delete', danger: true },
    ],
  },
  { x: 216, y: 72 },
);

// Placed as if the first card of the first board column was right-clicked. The
// card starts at x = 204, like the column name, and y = 90 (name top 66 + name
// line 16 + --card-gap 8). The point is 36px right of and 22px below that
// corner.
const cardMenu = menuOverlay(
  {
    items: [
      { id: 'edit', label: 'Edit' },
      { id: 'delete', label: 'Delete', danger: true },
    ],
  },
  { x: 240, y: 112 },
);

const warningToast = toastOverlay({
  title: 'Lists recovered',
  message: 'Lists were recovered from a backup.',
});

const longMessageToast = toastOverlay({
  title: 'Lists recovered',
  message:
    'Lists were recovered from a backup. The damaged file was kept as /home/user/.local/share/todify/lists.corrupt-2026-11-24T10-15-00.json',
});

const longTitleToast = toastOverlay({
  title: 'Could not save the startup snapshot of your lists',
  message: 'Todify will keep working, but there is no copy of the lists from before this session.',
  detail: `${DATA_DIR}temp_startup_lists.json: Permission denied (os error 13)`,
});

const longTitleToastExpanded = toastOverlay({ ...longTitleToast.props, detailExpanded: true });

const longPathToast = toastOverlay({
  ...longTitleToast.props,
  detail: `${LONG_DATA_PATH}: Permission denied (os error 13)`,
  detailExpanded: true,
});

const autosaveErrorToast = toastOverlay({
  title: 'Could not save lists',
  message: 'Your changes are still here. Todify will try again after your next change.',
  detail: `${DATA_DIR}temp_lists.json: Permission denied (os error 13)`,
});

const autosaveErrorToastExpanded = toastOverlay({
  ...autosaveErrorToast.props,
  detailExpanded: true,
});

const settingsLoadErrorToast = toastOverlay({
  title: 'Could not load settings',
  message:
    'Todify is using the default settings. The settings file is damaged or cannot be read.',
  detail: `${DATA_DIR}preferences.json: expected value at line 1 column 1`,
});

const settingsLoadErrorToastExpanded = toastOverlay({
  ...settingsLoadErrorToast.props,
  detailExpanded: true,
});

const settingsSaveErrorToast = toastOverlay({
  title: 'Could not save settings',
  message: 'The new theme stays until you close Todify. Choose it again to retry.',
  detail: `${DATA_DIR}temp_preferences.json: Permission denied (os error 13)`,
});

const settingsSaveErrorToastExpanded = toastOverlay({
  ...settingsSaveErrorToast.props,
  detailExpanded: true,
});

/**
 * Builds a Welcome scene.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {boolean} loading - value of the `loading` prop
 * @param {SceneOverlay} [overlay] - overlay on top of the screen
 * @returns {Scene}
 */
function welcomeScene(id, label, loading, overlay) {
  return {
    id,
    label,
    screen: Welcome,
    props: { loading },
    events: logEvents(['continue']),
    ...(overlay && { overlay }),
  };
}

/**
 * Builds a Home scene.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {ReadonlyArray<import('../fixtures/model.js').List>} lists - fixture set to show
 * @param {Object} [options]
 * @param {boolean} [options.readOnly] - value of the `readOnly` prop
 * @param {SceneOverlay} [options.overlay] - overlay on top of the screen
 * @returns {Scene}
 */
function homeScene(id, label, lists, { readOnly = false, overlay } = {}) {
  return {
    id,
    label,
    screen: Home,
    props: { lists, readOnly },
    events: logEvents([
      'select',
      'create',
      'import',
      'export-all',
      'menu',
      'home',
      'settings',
    ]),
    ...(overlay && { overlay }),
  };
}

/**
 * Builds a List scene. The first list of the set is selected unless
 * `selectedId` says otherwise; pass `null` to select nothing.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {ReadonlyArray<import('../fixtures/model.js').List>} lists - fixture set to show
 * @param {Object} [options]
 * @param {number | null} [options.selectedId] - id of the selected list
 * @param {boolean} [options.readOnly] - value of the `readOnly` prop
 * @param {import('../widgets/Table.vue').Drag | null} [options.drag] - value of the `drag` prop
 * @param {SceneOverlay} [options.overlay] - overlay on top of the screen
 * @returns {Scene}
 */
function listScene(
  id,
  label,
  lists,
  { selectedId = lists[0].id, readOnly = false, drag = null, overlay } = {},
) {
  return {
    id,
    label,
    screen: List,
    props: { lists, selectedId, readOnly, drag },
    events: logEvents([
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
    ]),
    ...(overlay && { overlay }),
  };
}

/**
 * Builds a Settings scene with the dark blue theme selected.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {Object} [options]
 * @param {boolean} [options.themeMenuOpen] - value of the `themeMenuOpen` prop
 * @param {string} [options.dataPath] - path of the data file
 * @param {SceneOverlay} [options.overlay] - overlay on top of the screen
 * @returns {Scene}
 */
function settingsScene(id, label, { themeMenuOpen = false, dataPath = DATA_PATH, overlay } = {}) {
  return {
    id,
    label,
    screen: Settings,
    props: { theme: 'dark-blue', themes, themeMenuOpen, dataPath, version: APP_VERSION },
    events: logEvents(['theme', 'back']),
    ...(overlay && { overlay }),
  };
}

/** @type {Scene[]} */
const records = [
  welcomeScene('welcome', 'Welcome', false),
  welcomeScene('welcome-loading', 'Welcome · loading', true),
  welcomeScene('welcome-warning', 'Welcome · warning', false, warningToast),
  welcomeScene(
    'welcome-load-error-work-anyway',
    'Welcome · load error, work anyway',
    true,
    loadErrorWorkAnyway,
  ),
  welcomeScene('welcome-load-error-mvp', 'Welcome · load error, MVP', true, loadErrorMvp),
  welcomeScene(
    'welcome-load-error-mvp-details',
    'Welcome · load error, MVP, details',
    true,
    loadErrorMvpLongPath,
  ),
  welcomeScene('welcome-data-folder-error', 'Welcome · data folder error', true, dataFolderError),
  welcomeScene('welcome-lock-error', 'Welcome · lock error', true, lockError),
  homeScene('home', 'Home', typicalLists),
  homeScene('home-no-lists', 'Home · no lists', noLists),
  homeScene('home-read-only', 'Home · read-only', typicalLists, { readOnly: true }),
  homeScene('home-no-lists-read-only', 'Home · no lists, read-only', noLists, { readOnly: true }),
  homeScene('home-create', 'Home · new list', typicalLists, { overlay: createList() }),
  homeScene('home-empty-create', 'Home · no lists, new list', noLists, {
    overlay: createList(),
  }),
  homeScene('home-import-conflict', 'Home · import conflict', typicalLists, {
    overlay: importConflictOverlay([typicalLists[0].name]),
  }),
  homeScene('home-import-conflict-many', 'Home · import conflict, many', typicalLists, {
    overlay: importConflictOverlay(typicalLists.slice(0, 3).map((list) => list.name)),
  }),
  homeScene('home-import-conflict-long-name', 'Home · import conflict, long name', longNames, {
    overlay: importConflictOverlay([longNames[0].name]),
  }),
  homeScene('home-export-error', 'Home · export error', typicalLists, { overlay: exportError }),
  homeScene('home-export-error-details', 'Home · export error, details', typicalLists, {
    overlay: exportErrorExpanded,
  }),
  homeScene('home-import-error', 'Home · import error', typicalLists, { overlay: importError }),
  homeScene('home-import-error-details', 'Home · import error, details', typicalLists, {
    overlay: importErrorExpanded,
  }),
  listScene('list-selected', 'List · selected', typicalLists),
  listScene('list-unselected', 'List · unselected', typicalLists, { selectedId: null }),
  listScene('list-empty', 'List · empty', emptyList),
  listScene('list-no-cards', 'List · no cards', noCards),
  listScene('list-long-names', 'List · long names', longNames),
  listScene('list-many-cards', 'List · many cards', manyCards),
  listScene('list-many-lists', 'List · many lists', manyLists),
  listScene('list-read-only', 'List · read-only', typicalLists, { readOnly: true }),
  listScene('list-empty-read-only', 'List · empty, read-only', emptyList, { readOnly: true }),
  listScene('list-card-properties', 'List · card properties', propertyLists),
  listScene('list-card-properties-read-only', 'List · card properties, read-only', propertyLists, {
    readOnly: true,
  }),
  // The card with every property, to between the first two cards of the second column.
  listScene('list-card-properties-drag', 'List · card properties, drag card', propertyLists, {
    drag: firstCardDrag(propertyLists, 1, 1),
  }),
  listScene(
    'list-card-properties-long-names',
    'List · card properties, long names',
    longPropertyNames,
  ),
  listScene('list-sorted', 'List · sorted', sortedLists),
  listScene('list-sorted-read-only', 'List · sorted, read-only', sortedLists, { readOnly: true }),
  listScene('list-sorted-long-name', 'List · sorted, long name', sortedLongName),
  // The first card of the sorted first column, which has no date, to the second
  // column: the sort puts it after the other cards without one.
  listScene('list-sorted-drag-card', 'List · sorted, drag card to other column', sortedLists, {
    drag: firstCardDrag(sortedLists, 1, 2),
  }),
  listScene('list-sort-none', 'List · sort, none', propertyLists, {
    overlay: sortOverlay({ properties: propertyLists[0].properties }),
  }),
  listScene('list-sort-property', 'List · sort, by property', sortedLists, {
    overlay: sortOverlay({ properties: sortedLists[0].properties, ...sortedLists[0].sort }),
  }),
  listScene('list-sort-long-names', 'List · sort, long property names', longPropertyNames, {
    overlay: sortOverlay({
      properties: longPropertyNames[0].properties,
      propertyId: longPropertyNames[0].properties[0].id,
    }),
  }),
  listScene('list-properties', 'List · properties', propertyLists, {
    overlay: propertiesOverlay(propertyLists[0].properties),
  }),
  listScene('list-properties-empty', 'List · properties, none', typicalLists, {
    overlay: propertiesOverlay(typicalLists[0].properties),
  }),
  listScene('list-properties-scrolled', 'List · properties, scrolled', propertyLists, {
    overlay: propertiesOverlay(manyProperties),
  }),
  listScene('list-create-property', 'List · new property', propertyLists, {
    overlay: propertyFormOverlay({ mode: 'create', name: '', kind: 'text' }),
  }),
  listScene('list-create-checkbox-property', 'List · new Checkbox property', propertyLists, {
    overlay: propertyFormOverlay({ mode: 'create', name: 'Paid', kind: 'bool' }),
  }),
  listScene('list-edit-choice-property', 'List · edit Choice property', propertyLists, {
    overlay: editChoice(),
  }),
  listScene(
    'list-edit-choice-property-unnamed-option',
    'List · edit Choice property, unnamed option',
    propertyLists,
    {
      overlay: editChoice({
        options: [...choiceProperty.options, { name: '' }],
        error: 'Every option needs a name',
      }),
    },
  ),
  listScene(
    'list-edit-choice-property-no-options',
    'List · edit Choice property, no options',
    propertyLists,
    { overlay: editChoice({ options: [], error: 'Add at least one option' }) },
  ),
  listScene('list-delete-property-confirm', 'List · delete property confirmation', propertyLists, {
    overlay: deletePropertyConfirm,
  }),
  listScene('list-delete-options-confirm', 'List · delete options confirmation', propertyLists, {
    overlay: deleteOptionsConfirm,
  }),
  listScene('list-create-card-properties', 'List · new card, properties', propertyLists, {
    overlay: propertyCardForm(propertyLists[0], null),
  }),
  listScene('list-edit-card-properties', 'List · edit card, properties', propertyLists, {
    overlay: propertyCardForm(propertyLists[0], propertyLists[0].columns[0].cards[0]),
  }),
  // "Estimate" is property 1 and "Deadline" property 2 of the typical list.
  listScene('list-edit-card-properties-errors', 'List · edit card, property errors', propertyLists, {
    overlay: propertyCardForm(propertyLists[0], propertyLists[0].columns[0].cards[0], {
      values: { 1: '2.5', 2: '31.12.2026' },
      errors: { 1: 'Enter a whole number', 2: 'Use the format YYYY-MM-DD' },
    }),
  }),
  listScene('list-edit-card-checkboxes', 'List · edit card, checkboxes', propertyLists, {
    overlay: propertyCardForm(checkboxList, propertyLists[0].columns[0].cards[0], {
      values: { 0: true },
    }),
  }),
  listScene(
    'list-edit-card-properties-long-names',
    'List · edit card, long property names',
    longPropertyNames,
    {
      overlay: propertyCardForm(longPropertyNames[0], longPropertyNames[0].columns[0].cards[0]),
    },
  ),
  listScene('list-context-menu', 'List · context menu', typicalLists, { overlay: listMenu }),
  listScene('list-context-menu-read-only', 'List · context menu, read-only', typicalLists, {
    readOnly: true,
    overlay: readOnlyListMenu,
  }),
  listScene('list-column-menu', 'List · column menu', typicalLists, { overlay: columnMenu }),
  listScene('list-card-menu', 'List · card menu', typicalLists, { overlay: cardMenu }),
  listScene('list-create-column', 'List · new column', typicalLists, {
    overlay: createColumn(),
  }),
  listScene('list-rename-column', 'List · rename column', typicalLists, {
    overlay: renameColumn(typicalLists[0].columns[0].name),
  }),
  listScene('list-delete-column-confirm', 'List · delete column confirmation', typicalLists, {
    overlay: deleteColumnConfirm(typicalLists[0].columns[0].name),
  }),
  listScene('list-create-card', 'List · new card', typicalLists, { overlay: createCard() }),
  listScene('list-edit-card', 'List · edit card', typicalLists, {
    overlay: editCard(typicalLists[0].columns[0].cards[0]),
  }),
  listScene('list-edit-card-long-description', 'List · edit card, long description', typicalLists, {
    overlay: editCard({
      ...typicalLists[0].columns[0].cards[0],
      description: LONG_CARD_DESCRIPTION,
    }),
  }),
  listScene('list-delete-card-confirm', 'List · delete card confirmation', typicalLists, {
    overlay: deleteCardConfirm(typicalLists[0].columns[0].cards[0].name),
  }),
  // The first column, to between the second and the third.
  listScene('list-drag-column', 'List · drag column', typicalLists, {
    drag: columnDrag(typicalLists, 0, 1),
  }),
  // The first column, to after the last one, before "Add column". The board
  // has to be scrolled to the right to see the whole dragged column.
  listScene('list-drag-column-to-end', 'List · drag column to the end', typicalLists, {
    drag: columnDrag(typicalLists, 0, typicalLists[0].columns.length - 1),
  }),
  // The first card of the first column, down to third place, between the cards
  // that are third and fourth without a drag.
  listScene('list-drag-card-same-column', 'List · drag card, same column', typicalLists, {
    drag: firstCardDrag(typicalLists, 0, 2),
  }),
  // The first card of the first column, to between the two cards of the second.
  listScene('list-drag-card-other-column', 'List · drag card, other column', typicalLists, {
    drag: firstCardDrag(typicalLists, 1, 1),
  }),
  // The first card of the first column, into the empty second column.
  listScene('list-drag-card-empty-column', 'List · drag card, empty column', emptyTargetColumn, {
    drag: firstCardDrag(emptyTargetColumn, 1, 0),
  }),
  // The first card of the first column, with the cursor outside the board.
  listScene('list-drag-outside-board', 'List · drag, cursor outside the board', typicalLists, {
    drag: firstCardDrag(typicalLists, null, null),
  }),
  listScene('list-rename', 'List · rename list', typicalLists, {
    overlay: renameList(typicalLists[0].name),
  }),
  listScene('list-delete-confirm', 'List · delete confirmation', typicalLists, {
    overlay: deleteConfirm(typicalLists[0].name),
  }),
  listScene('list-delete-confirm-long-name', 'List · delete confirmation, long name', longNames, {
    overlay: deleteConfirm(longNames[0].name),
  }),
  listScene('list-save-error', 'List · save error', typicalLists, { overlay: saveError }),
  listScene('list-save-error-details', 'List · save error, details', typicalLists, {
    overlay: saveErrorExpanded,
  }),
  listScene('list-save-error-no-detail', 'List · save error, no detail', typicalLists, {
    overlay: saveErrorNoDetail,
  }),
  listScene('list-unsaved-changes', 'List · unsaved changes', typicalLists, {
    overlay: unsavedChangesOverlay({}),
  }),
  listScene(
    'list-unsaved-changes-save-failed',
    'List · unsaved changes, save failed',
    typicalLists,
    { overlay: unsavedChangesOverlay({ saveFailed: true }) },
  ),
  listScene('list-warning-toast', 'List · warning toast', typicalLists, {
    overlay: warningToast,
  }),
  listScene('list-toast-long-message', 'List · toast, long message', typicalLists, {
    overlay: longMessageToast,
  }),
  listScene('list-toast-long-title', 'List · toast, long title', typicalLists, {
    overlay: longTitleToast,
  }),
  listScene('list-toast-long-title-details', 'List · toast, long title, details', typicalLists, {
    overlay: longTitleToastExpanded,
  }),
  listScene('list-toast-long-path-details', 'List · toast, long path, details', typicalLists, {
    overlay: longPathToast,
  }),
  listScene('list-autosave-error', 'List · autosave error', typicalLists, {
    overlay: autosaveErrorToast,
  }),
  listScene('list-autosave-error-details', 'List · autosave error, details', typicalLists, {
    overlay: autosaveErrorToastExpanded,
  }),
  settingsScene('settings', 'Settings'),
  settingsScene('settings-theme-menu-open', 'Settings · theme menu', { themeMenuOpen: true }),
  settingsScene('settings-long-path', 'Settings · long path', { dataPath: LONG_DATA_PATH }),
  settingsScene('settings-load-error', 'Settings · load error', {
    overlay: settingsLoadErrorToast,
  }),
  settingsScene('settings-load-error-details', 'Settings · load error, details', {
    overlay: settingsLoadErrorToastExpanded,
  }),
  settingsScene('settings-save-error', 'Settings · save error', {
    overlay: settingsSaveErrorToast,
  }),
  settingsScene('settings-save-error-details', 'Settings · save error, details', {
    overlay: settingsSaveErrorToastExpanded,
  }),
];

const ids = new Set();
for (const { id } of records) {
  if (ids.has(id)) {
    throw new Error(`Duplicate scene id: "${id}"`);
  }
  ids.add(id);
}

/**
 * Every scene in the order the gallery shows them. The array and each record
 * are frozen. The gallery keeps only the id of the selected scene in its Vue
 * state and looks the record up by id. Vue does not wrap frozen objects in a
 * reactive proxy, so the screen components inside the records are not turned
 * into reactive objects, which would trigger a warning.
 *
 * @type {ReadonlyArray<Readonly<Scene>>}
 */
export const scenes = Object.freeze(records.map((record) => Object.freeze(record)));
