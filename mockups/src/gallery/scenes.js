/**
 * The single source of truth for the scene gallery. A scene is one screen in one
 * state, optionally with an overlay (a dialog or a toast) on top of it. This
 * file holds the `Scene` and `SceneOverlay` typedefs, the helper that builds
 * the event handlers, and the `scenes` array in display order.
 *
 * It holds data only: no templates, no styles, no state. The frame component
 * that renders a scene, the scene list, and the URL hash handling are not here.
 * Fixture data comes only from `../fixtures/index.js`.
 *
 * The gallery frame and the scene list import this file.
 */

import Welcome from '../screens/Welcome.vue';
import Home from '../screens/Home.vue';
import { typicalLists, noLists } from '../fixtures/index.js';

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

/** @type {Scene[]} */
const records = [
  {
    id: 'welcome',
    label: 'Welcome',
    screen: Welcome,
    props: { loading: false },
    events: logEvents(['continue']),
  },
  {
    id: 'home',
    label: 'Home',
    screen: Home,
    props: { lists: typicalLists },
    events: logEvents(['select', 'create', 'delete', 'home', 'settings']),
  },
  {
    id: 'home-no-lists',
    label: 'Home, no lists',
    screen: Home,
    props: { lists: noLists },
    events: logEvents(['select', 'create', 'delete', 'home', 'settings']),
  },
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
