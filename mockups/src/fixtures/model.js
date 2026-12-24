/**
 * Shape of the fixture data. It mirrors what `core` exposes through public
 * getters (see `core/src/models/`), not the `lists.json` storage format.
 * There is no `next_id` and no maps: lists, columns, and cards are arrays.
 *
 * Names of Rust getters are given as `Type::getter`.
 */

/**
 * One option of a 'choice' property. Its position in `Property.options` is its
 * place; there is no separate `place` field.
 *
 * @typedef {object} PropertyOption
 * @property {number} id
 *   Integer 0-65535 (Rust `u16`). Unique within its property.
 * @property {string} name
 *   Not empty after trimming whitespace.
 */

/**
 * The kind of value a property holds. It never changes after the property is
 * created.
 *
 * @typedef {'text' | 'number' | 'date' | 'priority' | 'bool' | 'choice'} PropertyKind
 */

/**
 * A property that every card of a list can fill in.
 *
 * @typedef {object} Property
 * @property {number} id
 *   Integer 0-65535 (Rust `u16`). Unique within its list.
 * @property {string} name
 *   Not empty after trimming whitespace. Names may repeat.
 * @property {PropertyKind} kind
 * @property {PropertyOption[]} options
 *   In display order. At least one for 'choice', empty for the other kinds.
 */

/**
 * The value of one property on one card. The type of `value` follows the kind
 * of the property: 'text' a trimmed, non-empty string; 'number' an integer (the
 * fixtures stay within the safe range of JavaScript, narrower than the Rust
 * `i64`); 'date' a `YYYY-MM-DD` string; 'priority' 'Low', 'Medium' or 'High';
 * 'choice' the id of one of the property's options; 'bool' (a checkbox) only
 * `true`, because an unchecked box is the same as no value.
 *
 * @typedef {object} PropertyValue
 * @property {number} propertyId
 * @property {string | number | boolean} value
 */

/**
 * A card inside a column. Mirrors `core/src/models/card.rs`.
 *
 * @typedef {object} Card
 * @property {number} id
 *   Integer 0-65535 (Rust `u16`). Unique within its column. Getter:
 *   `Card::get_id`.
 * @property {string} name
 *   Not empty after trimming whitespace. Getter: `Card::get_name`.
 * @property {string} description
 *   May be an empty string (the default for a new card). Getter:
 *   `Card::get_description`.
 * @property {number} place
 *   Integer 0-65535 (Rust `u16`). Position within its column: 0..n-1
 *   with no gaps and no duplicates. Getter: `Card::get_place`.
 * @property {PropertyValue[]} values
 *   Only the filled-in properties: at most one entry per property of the list.
 */

/**
 * A column inside a list. Mirrors `core/src/models/column.rs`.
 *
 * @typedef {object} Column
 * @property {number} id
 *   Integer 0-255 (Rust `u8`). Unique within its list. Getter:
 *   `Column::get_id`.
 * @property {string} name
 *   Not empty after trimming whitespace. Getter: `Column::get_name`.
 * @property {number} place
 *   Integer 0-255 (Rust `u8`). Position within its list: 0..n-1 with no
 *   gaps and no duplicates. Getter: `Column::get_place`.
 * @property {Card[]} cards
 *   Sorted by `place`. In a sorted list (`List.sort`) they are in display
 *   order instead, and `place` still holds the manual order, so it can differ
 *   from the index. `core` has no getter that returns all cards at once; it
 *   only has `Column::get_card_by_id` and `Column::get_card_by_name`, so this
 *   array is a fixture-level shape.
 */

/**
 * How the cards of a list are ordered on screen. It applies to every column on
 * its own and changes no `place`, so without it the manual order is back.
 *
 * Ascending puts a card without a value of the property first and descending
 * puts it last, because no value counts as the smallest one. A checkbox
 * without a value counts as `false`. A 'choice' is ordered by the order of its
 * options. Cards that compare equal stay in the order of `place`.
 *
 * @typedef {object} ListSort
 * @property {number} propertyId
 *   The property of the list to sort by.
 * @property {'ascending' | 'descending'} direction
 */

/**
 * A to-do list. Mirrors `core/src/models/list.rs`.
 *
 * @typedef {object} List
 * @property {number} id
 *   Integer 0-65535 (Rust `u16`). Unique among all lists. Getter:
 *   `List::get_id`.
 * @property {string} name
 *   Not empty after trimming whitespace. Getter: `List::get_name`.
 * @property {Column[]} columns
 *   Sorted by `place`. `core` has no getter that returns all columns at
 *   once; it only has `List::get_column_by_id` and
 *   `List::get_column_by_name`, so this array is a fixture-level shape.
 * @property {Property[]} properties
 *   In the order they were added, which is the order of their ids.
 * @property {ListSort | null} sort
 *   Saved with the list; null while the cards are in their manual order.
 */
