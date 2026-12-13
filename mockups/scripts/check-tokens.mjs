/*
 * Checks that no color or length literal exists outside src/tokens.css, the
 * "Components contain no literals" rule in the header of src/tokens.css.
 *
 * Scope, everything under src/, recursively:
 *   - .css files, except src/tokens.css,
 *   - .vue files, only their <template> and <style> blocks.
 * <script> blocks and .js files are skipped: fixtures and scenes hold message
 * texts that would raise false alarms, and styles are not set there.
 * Comments are ignored. A .vue block is found only if its opening tag starts a
 * line.
 *
 * Rules, each match is an error:
 *   - hex:            "#" followed by 3 to 8 hex digits and a word boundary,
 *   - color-function: rgb(, rgba(, hsl( or hsla(,
 *   - length:         a number with the unit px, em or rem (%, vh, vw and
 *                     unitless numbers are allowed),
 *   - named-color:    a CSS named color as a standalone word (transparent,
 *                     currentColor and inherit are allowed).
 *
 * Run from mockups/: npm run check:tokens
 * Exit code: 0 when nothing is found, 1 otherwise.
 */

import { readdirSync, readFileSync } from 'node:fs';
import { extname, join, relative, sep } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT_DIR = fileURLToPath(new URL('..', import.meta.url));
const SOURCE_DIR = join(ROOT_DIR, 'src');
const TOKENS_FILE = join(SOURCE_DIR, 'tokens.css');

const NAMED_COLORS = `
  aliceblue antiquewhite aqua aquamarine azure beige bisque black
  blanchedalmond blue blueviolet brown burlywood cadetblue chartreuse
  chocolate coral cornflowerblue cornsilk crimson cyan darkblue darkcyan
  darkgoldenrod darkgray darkgreen darkgrey darkkhaki darkmagenta
  darkolivegreen darkorange darkorchid darkred darksalmon darkseagreen
  darkslateblue darkslategray darkslategrey darkturquoise darkviolet deeppink
  deepskyblue dimgray dimgrey dodgerblue firebrick floralwhite forestgreen
  fuchsia gainsboro ghostwhite gold goldenrod gray green greenyellow grey
  honeydew hotpink indianred indigo ivory khaki lavender lavenderblush
  lawngreen lemonchiffon lightblue lightcoral lightcyan lightgoldenrodyellow
  lightgray lightgreen lightgrey lightpink lightsalmon lightseagreen
  lightskyblue lightslategray lightslategrey lightsteelblue lightyellow lime
  limegreen linen magenta maroon mediumaquamarine mediumblue mediumorchid
  mediumpurple mediumseagreen mediumslateblue mediumspringgreen
  mediumturquoise mediumvioletred midnightblue mintcream mistyrose moccasin
  navajowhite navy oldlace olive olivedrab orange orangered orchid
  palegoldenrod palegreen paleturquoise palevioletred papayawhip peachpuff
  peru pink plum powderblue purple rebeccapurple red rosybrown royalblue
  saddlebrown salmon sandybrown seagreen seashell sienna silver skyblue
  slateblue slategray slategrey snow springgreen steelblue tan teal thistle
  tomato turquoise violet wheat white whitesmoke yellow yellowgreen
`
  .trim()
  .split(/\s+/);

const RULES = [
  { name: 'hex', pattern: /#[0-9a-f]{3,8}\b/gi },
  { name: 'color-function', pattern: /(?:rgba?|hsla?)\(/gi },
  { name: 'length', pattern: /(?<![\p{L}\p{N}.])(?:\d*\.)?\d+(?:px|rem|em)(?![\p{L}\p{N}-])/giu },
  {
    name: 'named-color',
    pattern: new RegExp(`(?<![\\p{L}\\p{N}-])(?:${NAMED_COLORS.join('|')})(?![\\p{L}\\p{N}-])`, 'giu'),
  },
];

/** Paths of the files to scan, in a stable order. */
function collectFiles() {
  return readdirSync(SOURCE_DIR, { recursive: true })
    .map((name) => join(SOURCE_DIR, name))
    .filter((path) => ['.css', '.vue'].includes(extname(path)) && path !== TOKENS_FILE)
    .sort();
}

/**
 * The <template> and <style> blocks of a .vue file, with their offsets. Top
 * level comments and <script> blocks are matched only to be skipped. The
 * template match is greedy, so that it does not stop at a nested </template>.
 */
function extractVueBlocks(source) {
  const pattern =
    /<!--[\s\S]*?-->|^<script\b[\s\S]*?<\/script>|^<style\b[\s\S]*?<\/style>|^<template\b[\s\S]*<\/template>/gm;
  return [...source.matchAll(pattern)]
    .map((match) => ({
      type: match[0].startsWith('<style') ? 'style' : match[0].startsWith('<template') ? 'template' : null,
      offset: match.index,
      text: match[0],
    }))
    .filter((block) => block.type !== null);
}

/** Replaces comments with spaces and keeps newlines, so positions do not move. */
function blankComments({ type, text }) {
  const comment = type === 'template' ? /<!--[\s\S]*?-->/g : /\/\*[\s\S]*?\*\//g;
  return text.replace(comment, (match) => match.replace(/[^\n]/g, ' '));
}

/** All rule matches in one file, in the order they appear. */
function checkFile(path) {
  const source = readFileSync(path, 'utf8');
  const blocks = extname(path) === '.vue' ? extractVueBlocks(source) : [{ type: 'style', offset: 0, text: source }];
  const file = relative(ROOT_DIR, path).split(sep).join('/');

  const hits = blocks.flatMap((block) => {
    const text = blankComments(block);
    return RULES.flatMap(({ name, pattern }) =>
      [...text.matchAll(pattern)].map((match) => ({ index: block.offset + match.index, match: match[0], rule: name })),
    );
  });

  return hits
    .sort((first, second) => first.index - second.index)
    .map((hit) => ({ ...hit, file, line: source.slice(0, hit.index).split('\n').length }));
}

/** Prints the result and sets the exit code. */
function report(hits) {
  if (hits.length === 0) {
    console.log('No literals outside src/tokens.css');
    return;
  }
  for (const { file, line, match, rule } of hits) {
    console.log(`${file}:${line}: ${match} (${rule})`);
  }
  console.log(`${hits.length} ${hits.length === 1 ? 'literal' : 'literals'} found`);
  process.exitCode = 1;
}

report(collectFiles().flatMap(checkFile));
