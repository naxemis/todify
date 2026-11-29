/**
 * The single source of truth for the scene gallery. A scene is one screen in one
 * state, optionally with an overlay (a dialog or a toast) on top of it. This
 * file holds the `Scene` and `SceneOverlay` typedefs, the helper that builds
 * the event handlers, one small builder per screen, and the `scenes` array in
 * display order. The scenes so far are plain screens without overlays.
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
import {
  typicalLists,
  noLists,
  emptyList,
  noCards,
  longNames,
  manyLists,
  manyCards,
  themes,
} from '../fixtures/index.js';

/**
 * An overlay shown on top of a screen.
 *
 * @typedef {Object} SceneOverlay
 * @property {'dialog' | 'toast'} kind - decides the layer: a dialog is centered on a dimmed backdrop, a toast sits in the bottom right corner with no backdrop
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
const APP_VERSION = '0.1.0';

/**
 * Builds a Welcome scene.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {boolean} loading - value of the `loading` prop
 * @returns {Scene}
 */
function welcomeScene(id, label, loading) {
  return {
    id,
    label,
    screen: Welcome,
    props: { loading },
    events: logEvents(['continue']),
  };
}

/**
 * Builds a Home scene.
 *
 * @param {string} id - scene id
 * @param {string} label - caption in the scene list
 * @param {ReadonlyArray<import('../fixtures/model.js').List>} lists - fixture set to show
 * @param {boolean} [readOnly] - value of the `readOnly` prop
 * @returns {Scene}
 */
function homeScene(id, label, lists, readOnly = false) {
  return {
    id,
    label,
    screen: Home,
    props: { lists, readOnly },
    events: logEvents(['select', 'create', 'delete', 'home', 'settings']),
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
 * @returns {Scene}
 */
function listScene(id, label, lists, { selectedId = lists[0].id, readOnly = false } = {}) {
  return {
    id,
    label,
    screen: List,
    props: { lists, selectedId, readOnly },
    events: logEvents(['select', 'delete', 'home', 'settings']),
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
 * @returns {Scene}
 */
function settingsScene(id, label, { themeMenuOpen = false, dataPath = DATA_PATH } = {}) {
  return {
    id,
    label,
    screen: Settings,
    props: { theme: 'dark-blue', themes, themeMenuOpen, dataPath, version: APP_VERSION },
    events: logEvents(['theme', 'back']),
  };
}

/** @type {Scene[]} */
const records = [
  welcomeScene('welcome', 'Welcome', false),
  welcomeScene('welcome-loading', 'Welcome · loading', true),
  homeScene('home', 'Home', typicalLists),
  homeScene('home-no-lists', 'Home · no lists', noLists),
  homeScene('home-read-only', 'Home · read-only', typicalLists, true),
  listScene('list-selected', 'List · selected', typicalLists),
  listScene('list-unselected', 'List · unselected', typicalLists, { selectedId: null }),
  listScene('list-empty', 'List · empty', emptyList),
  listScene('list-no-cards', 'List · no cards', noCards),
  listScene('list-long-names', 'List · long names', longNames),
  listScene('list-many-cards', 'List · many cards', manyCards),
  listScene('list-many-lists', 'List · many lists', manyLists),
  listScene('list-read-only', 'List · read-only', typicalLists, { readOnly: true }),
  settingsScene('settings', 'Settings'),
  settingsScene('settings-theme-menu-open', 'Settings · theme menu', { themeMenuOpen: true }),
  settingsScene('settings-long-path', 'Settings · long path', { dataPath: LONG_DATA_PATH }),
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
