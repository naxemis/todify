/**
 * Typical fixture data for "normal" scenes: Home with several lists and List
 * with a selected list. Every list has 2-3 columns, no column is empty, and
 * nothing is long enough to need scrolling in a 640x480 window. Empty and
 * extreme cases live in separate fixtures.
 *
 * Everything is made with the builders from `build.js`, so `id` and `place`
 * are never typed by hand. The first list of a set is the richest one: the
 * scene gallery uses it as the selected list.
 */

import { card, column, list, lists, property } from './build.js';

/**
 * A typical set of four lists.
 *
 * @type {ReadonlyArray<import('./model.js').List>}
 */
export const typicalLists = lists([
  list('Groceries', [
    column('To buy', [
      card('Oat milk', 'Two cartons, unsweetened.'),
      card('Sourdough bread'),
      card('Cherry tomatoes', 'The small ones on the vine.'),
      card('Olive oil'),
      card('Greek yogurt'),
      card('Basil'),
    ]),
    column('In the cart', [
      card('Eggs', 'A dozen, free range.'),
      card('Spaghetti'),
    ]),
    column('Bought', [
      card('Coffee beans', 'Medium roast, one kilogram.'),
      card('Bananas'),
      card('Parmesan'),
    ]),
  ]),
  list('Work', [
    column('To do', [
      card('Write the release notes', 'Cover only user-visible changes.'),
      card('Review the open pull request'),
      card('Plan next sprint'),
    ]),
    column('In progress', [
      card('Fix the login timeout', 'Reproduces only on slow networks.'),
      card('Update the onboarding guide'),
    ]),
    column('Done', [
      card('Reply to the vendor email'),
      card('Archive the old reports'),
    ]),
  ]),
  list('Home renovation', [
    column('Planned', [
      card('Paint the hallway', 'Light grey, two coats.'),
      card('Replace the bathroom tiles'),
      card('Buy new curtains'),
    ]),
    column('Done', [
      card('Fix the leaking tap'),
      card('Install the ceiling lamp', 'Warm white bulbs.'),
    ]),
  ]),
  list('Weekend trip', [
    column('Ideas', [
      card('Hike to the lake', 'About two hours one way.'),
      card('Visit the old town'),
    ]),
    column('Booked', [
      card('Train tickets', 'Leaves at 8:15 on Saturday.'),
      card('Cabin for two nights'),
    ]),
  ]),
]);

/**
 * The "Product launch" list: one property of each kind. The cards fill in all,
 * some, or none of the properties.
 *
 * @param {import('./build.js').SortDraft | null} [sort]
 * @returns {import('./build.js').ListDraft}
 */
function productLaunch(sort = null) {
  return list(
    'Product launch',
    [
      column('To do', [
        card('Write the announcement', 'Blog and newsletter.', {
          Owner: 'Marketing team',
          Estimate: 3,
          Deadline: '2026-12-31',
          Priority: 'High',
          Status: 'Waiting for review',
          Paid: true,
        }),
        card('Record the demo video', '', { Estimate: 5, Priority: 'Medium', Status: 'Blocked' }),
      ]),
      column('In progress', [
        card('Set up the landing page', '', { Deadline: '2026-12-28', Status: 'Blocked' }),
        card('Test the installer', 'Windows and Linux.', {
          Owner: 'QA',
          Priority: 'Low',
          Status: 'Ready',
          Paid: true,
        }),
        card('Update the screenshots'),
      ]),
    ],
    [
      property('Owner', 'text'),
      property('Estimate', 'number'),
      property('Deadline', 'date'),
      property('Priority', 'priority'),
      property('Status', 'choice', ['Blocked', 'Waiting for review', 'Ready']),
      property('Paid', 'bool'),
    ],
    sort,
  );
}

/**
 * Puts the cards of a list draft in display order. The builders do not sort, so
 * the order of a sorted list is written by hand. Each card keeps its `place`.
 *
 * @param {import('./build.js').ListDraft} draft
 * @param {number[][]} places - for each column, the places of its cards in display order
 * @returns {import('./build.js').ListDraft}
 */
function inDisplayOrder(draft, places) {
  return {
    ...draft,
    columns: draft.columns.map((col, index) => ({
      ...col,
      cards: places[index].map((place) => col.cards[place]),
    })),
  };
}

/** The list without properties next to "Product launch". */
function shortGroceries() {
  return list('Groceries', [column('To buy', [card('Bread'), card('Eggs')])]);
}

/**
 * A list with properties next to a list without them.
 *
 * @type {ReadonlyArray<import('./model.js').List>}
 */
export const propertyLists = lists([productLaunch(), shortGroceries()]);

/**
 * The lists of `propertyLists`, with the first one sorted by "Deadline",
 * ascending: in each column the cards without a date come first, in their
 * manual order.
 *
 * @type {ReadonlyArray<import('./model.js').List>}
 */
export const sortedLists = lists([
  inDisplayOrder(productLaunch({ property: 'Deadline', direction: 'ascending' }), [
    [1, 0],
    [1, 2, 0],
  ]),
  shortGroceries(),
]);
