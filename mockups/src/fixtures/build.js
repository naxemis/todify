/**
 * Builders for fixture data. They do what the managers in `core` do
 * (`core/src/managers/*_manager.rs`): trim names, reject empty names, and
 * assign `id` and `place`, so nobody types them by hand. They also reject a
 * property value that does not fit the kind of its property. The output has the
 * shape described in `model.js`.
 *
 * IDs and places are assigned from 0 in array order. One call to `buildLists`
 * plays the role of one `ListManager`, so there is no module-level counter and
 * the result does not depend on import order.
 */

/**
 * A card before its column assigns `id` and `place`.
 *
 * @typedef {object} CardDraft
 * @property {string} name
 * @property {string} description
 * @property {ValueDrafts} values
 */

/**
 * Property values of a card before its list assigns ids: property name to
 * value. A 'choice' value is the name of the option. A checked 'bool' is
 * `true`; an unchecked one is left out.
 *
 * @typedef {Record<string, string | number | boolean>} ValueDrafts
 */

/**
 * A card that its column has numbered, with values not resolved yet.
 *
 * @typedef {Omit<import('./model.js').Card, 'values'> & { values: ValueDrafts }} NumberedCard
 */

/**
 * The sort of a list before the list assigns ids: it names the property.
 *
 * @typedef {object} SortDraft
 * @property {string} property
 * @property {import('./model.js').ListSort['direction']} direction
 */

/**
 * A property before its list assigns `id`.
 *
 * @typedef {Omit<import('./model.js').Property, 'id'>} PropertyDraft
 */

/**
 * A column whose cards are already numbered, before its list assigns `id`
 * and `place`.
 *
 * @typedef {object} ColumnDraft
 * @property {string} name
 * @property {NumberedCard[]} cards
 */

/**
 * A list whose columns are already numbered, before the set assigns `id`.
 *
 * @typedef {object} ListDraft
 * @property {string} name
 * @property {import('./model.js').Column[]} columns
 * @property {import('./model.js').Property[]} properties
 * @property {import('./model.js').ListSort | null} sort
 */

// Largest count each ID type can number: `u8` holds 0..=255, `u16` 0..=65535.
const MAX_COLUMNS = 2 ** 8;
const MAX_CARDS = 2 ** 16;
const MAX_LISTS = 2 ** 16;
const MAX_PROPERTIES = 2 ** 16;
const MAX_OPTIONS = 2 ** 16;

const PROPERTY_KINDS = ['text', 'number', 'date', 'priority', 'bool', 'choice'];
const PRIORITIES = ['Low', 'Medium', 'High'];
const SORT_DIRECTIONS = ['ascending', 'descending'];

/**
 * Trims a name and rejects it when nothing is left, like `EmptyName` in `core`.
 *
 * @param {string} name
 * @param {'card' | 'column' | 'list' | 'property' | 'option'} kind
 * @returns {string}
 */
function cleanName(name, kind) {
  const trimmed = name.trim();
  if (trimmed === '') {
    throw new Error(`EmptyName: ${kind} name is empty after trimming`);
  }
  return trimmed;
}

/**
 * Throws when `count` items cannot all get an ID of the given type.
 *
 * @param {number} count
 * @param {number} max
 * @param {string} what
 * @param {string} idType
 */
function assertFits(count, max, what, idType) {
  if (count > max) {
    throw new Error(
      `IdOverflow: ${count} ${what} do not fit in ${idType} (max ${max})`,
    );
  }
}

/**
 * Builds a card draft.
 *
 * @param {string} name
 * @param {string} [description] Kept exactly as given (not trimmed).
 * @param {ValueDrafts} [values] Checked by `list`, which knows the properties.
 * @returns {CardDraft}
 */
export function card(name, description = '', values = {}) {
  return { name: cleanName(name, 'card'), description, values };
}

/**
 * Builds a column draft and numbers its cards (`id` = `place` = index).
 *
 * @param {string} name
 * @param {CardDraft[]} [cards]
 * @returns {ColumnDraft}
 */
export function column(name, cards = []) {
  const cleaned = cleanName(name, 'column');
  assertFits(cards.length, MAX_CARDS, 'cards', 'u16');
  return {
    name: cleaned,
    cards: cards.map((draft, index) => ({
      id: index,
      name: draft.name,
      description: draft.description,
      place: index,
      values: draft.values,
    })),
  };
}

/**
 * Builds a property draft and numbers its options (`id` = index).
 *
 * @param {string} name
 * @param {import('./model.js').PropertyKind} kind
 * @param {string[]} [optionNames] Only for 'choice', which needs at least one.
 * @returns {PropertyDraft}
 */
export function property(name, kind, optionNames = []) {
  const cleaned = cleanName(name, 'property');
  if (!PROPERTY_KINDS.includes(kind)) {
    throw new Error(`UnknownKind: "${kind}" is not a property kind`);
  }
  if (kind === 'choice' && optionNames.length === 0) {
    throw new Error(`NoOptions: choice property "${cleaned}" has no options`);
  }
  if (kind !== 'choice' && optionNames.length > 0) {
    throw new Error(`UnexpectedOptions: ${kind} property "${cleaned}" has options`);
  }
  assertFits(optionNames.length, MAX_OPTIONS, 'options', 'u16');
  return {
    name: cleaned,
    kind,
    options: optionNames.map((option, index) => ({ id: index, name: cleanName(option, 'option') })),
  };
}

/**
 * True for a real calendar day written as exactly `YYYY-MM-DD`.
 *
 * @param {string} text
 * @returns {boolean}
 */
function isDate(text) {
  const time = Date.parse(`${text}T00:00:00Z`);
  // Formatting the parsed day back rejects `2026-02-30` and `2026-1-5`.
  return !Number.isNaN(time) && new Date(time).toISOString().slice(0, 10) === text;
}

/**
 * The stored form of one value draft, or null when it does not fit the kind.
 *
 * @param {import('./model.js').Property} target
 * @param {string | number | boolean} draft
 * @returns {string | number | boolean | null}
 */
function parseValue(target, draft) {
  switch (target.kind) {
    case 'text':
      return typeof draft === 'string' && draft.trim() !== '' ? draft.trim() : null;
    case 'number':
      return Number.isSafeInteger(draft) ? draft : null;
    case 'date':
      return typeof draft === 'string' && isDate(draft) ? draft : null;
    case 'priority':
      return PRIORITIES.includes(draft) ? draft : null;
    case 'bool':
      return draft === true ? true : null;
    case 'choice':
      return target.options.find((option) => option.name === draft)?.id ?? null;
  }
}

/**
 * Turns the value drafts of one card into values, in the order of the
 * properties. A name must match exactly one property.
 *
 * @param {import('./model.js').Property[]} properties
 * @param {ValueDrafts} drafts
 * @returns {import('./model.js').PropertyValue[]}
 */
function resolveValues(properties, drafts) {
  for (const name of Object.keys(drafts)) {
    const matches = properties.filter((target) => target.name === name).length;
    if (matches !== 1) {
      throw new Error(`PropertyNotFound: ${matches} properties are named "${name}"`);
    }
  }
  return properties
    .filter((target) => Object.hasOwn(drafts, target.name))
    .map((target) => {
      const value = parseValue(target, drafts[target.name]);
      if (value === null) {
        throw new Error(
          `InvalidValue: "${drafts[target.name]}" is not a ${target.kind} value of "${target.name}"`,
        );
      }
      return { propertyId: target.id, value };
    });
}

/**
 * Turns the sort draft of a list into its sort. The name must match exactly one
 * property, as in `resolveValues`.
 *
 * @param {import('./model.js').Property[]} properties
 * @param {SortDraft} draft
 * @returns {import('./model.js').ListSort}
 */
function resolveSort(properties, draft) {
  const matches = properties.filter((target) => target.name === draft.property);
  if (matches.length !== 1) {
    throw new Error(`PropertyNotFound: ${matches.length} properties are named "${draft.property}"`);
  }
  if (!SORT_DIRECTIONS.includes(draft.direction)) {
    throw new Error(`UnknownDirection: "${draft.direction}" is not a sort direction`);
  }
  return { propertyId: matches[0].id, direction: draft.direction };
}

/**
 * Builds a list draft, numbers its columns (`id` = `place` = index) and its
 * properties (`id` = index), and resolves the values of its cards and its sort.
 * It does not sort the cards: that is the job of `core`.
 *
 * @param {string} name
 * @param {ColumnDraft[]} [columns]
 * @param {PropertyDraft[]} [properties]
 * @param {SortDraft | null} [sort]
 * @returns {ListDraft}
 */
export function list(name, columns = [], properties = [], sort = null) {
  const cleaned = cleanName(name, 'list');
  assertFits(columns.length, MAX_COLUMNS, 'columns', 'u8');
  assertFits(properties.length, MAX_PROPERTIES, 'properties', 'u16');
  const numbered = properties.map((draft, index) => ({ id: index, ...draft }));
  return {
    name: cleaned,
    columns: columns.map((draft, index) => ({
      id: index,
      name: draft.name,
      place: index,
      cards: draft.cards.map((c) => ({ ...c, values: resolveValues(numbered, c.values) })),
    })),
    properties: numbered,
    sort: sort === null ? null : resolveSort(numbered, sort),
  };
}

/**
 * Builds a whole set of lists, the counterpart of one `ListManager`. List IDs
 * start at 0. The result is deeply frozen and shares nothing with the drafts.
 *
 * @param {ListDraft[]} drafts
 * @returns {ReadonlyArray<import('./model.js').List>}
 */
export function lists(drafts) {
  assertFits(drafts.length, MAX_LISTS, 'lists', 'u16');
  return Object.freeze(
    drafts.map((draft, index) =>
      Object.freeze({
        id: index,
        name: draft.name,
        columns: Object.freeze(
          draft.columns.map((col) =>
            Object.freeze({
              id: col.id,
              name: col.name,
              place: col.place,
              cards: Object.freeze(
                col.cards.map((c) =>
                  Object.freeze({
                    ...c,
                    values: Object.freeze(c.values.map((v) => Object.freeze({ ...v }))),
                  }),
                ),
              ),
            }),
          ),
        ),
        properties: Object.freeze(
          draft.properties.map((p) =>
            Object.freeze({
              ...p,
              options: Object.freeze(p.options.map((o) => Object.freeze({ ...o }))),
            }),
          ),
        ),
        sort: draft.sort === null ? null : Object.freeze({ ...draft.sort }),
      }),
    ),
  );
}
