// What a product's tests hold its words to (`@wisent/errors/testing`):
// holding a text whole where some of its words are written by the run, a
// dependency, the system or the clock rather than by the product. The
// expected text is a template whose HOLE and MAYBE marks stand for those
// words, and every other character must be the text's own, in order, from its
// first character to its last. The Rust crate's `testing` module (feature
// `testing`) holds a text to a template the same way.

import assert from 'node:assert/strict';
import { fill as rendered, parts, unfilled } from '../declared/template.mjs';

/** What a template writes where the run, a dependency, the system or the clock says words the test cannot know: at least one character. */
export const HOLE = '{hole}';

/** What a template writes where a dependency may or may not put words around the product's own: any run of characters, none at all included. */
export const MAYBE = '{maybe}';

// One piece of a template: a character it says, the one character a HOLE owes, or any run.
const ONE = Symbol('one');
const ANY = Symbol('any');

/** `template` as the characters it says and the marks between them. */
function tokens(template) {
  const found = [];
  let rest = template;
  for (;;) {
    const hole = rest.indexOf(HOLE);
    const maybe = rest.indexOf(MAYBE);
    const mark = hole >= 0 && (maybe < 0 || hole < maybe) ? HOLE : maybe >= 0 ? MAYBE : null;
    if (mark === null) {
      found.push(...rest);
      return found;
    }
    const at = mark === HOLE ? hole : maybe;
    found.push(...rest.slice(0, at));
    if (mark === HOLE) found.push(ONE);
    found.push(ANY);
    rest = rest.slice(at + mark.length);
  }
}

/**
 * Whether `said` is `template` whole: every character of the template but its
 * marks, in order, the first at the start of `said` and the last at its end;
 * each HOLE one or more characters, each MAYBE any run, however the marks must
 * be placed for the rest to line up.
 */
export function whole(template, said) {
  const pattern = tokens(template);
  const text = [...said];
  let at = 0;
  let read = 0;
  // The last ANY passed, and where in the text the run it stands for ends.
  let widest = null;
  while (read < text.length) {
    const token = pattern[at];
    if (token === ANY) {
      widest = { any: at, until: read };
      at += 1;
      continue;
    }
    if (token === ONE || (token !== undefined && token === text[read])) {
      at += 1;
      read += 1;
      continue;
    }
    // The rest does not line up: let the last ANY take one character more.
    if (widest === null) return false;
    widest.until += 1;
    at = widest.any + 1;
    read = widest.until;
  }
  return pattern.slice(at).every((token) => token === ANY);
}

/** `said` is `template` whole, as `whole` reads it; `shown` says whose text it is. */
export function assertWhole(template, said, shown = 'the text') {
  assert.ok(
    whole(template, said),
    `${shown} is not, whole,\n${template}\n(each ${HOLE} one or more characters and each ${MAYBE} any run of the words of the run, a dependency, the system or the clock); it is:\n${said}`,
  );
}

/**
 * Whether `said` holds exactly one line `whole` as each of `templates`, in any
 * order, and no other. A line two templates match is given to whichever
 * leaves every template a line of its own.
 */
export function eachOnce(templates, said) {
  if (templates.length !== said.length) return false;
  const fits = templates.map((template) => said.flatMap((line, index) => (whole(template, line) ? [index] : [])));
  const heldBy = said.map(() => null);
  const place = (template, tried) => {
    for (const line of fits[template]) {
      if (tried[line]) continue;
      tried[line] = true;
      if (heldBy[line] === null || place(heldBy[line], tried)) {
        heldBy[line] = template;
        return true;
      }
    }
    return false;
  };
  return templates.every((_, template) => place(template, said.map(() => false)));
}

/**
 * `template` with each `{name}` placeholder `values[name]`, as the program's
 * renderer fills it. A placeholder `values` gives no value for is refused,
 * naming it: the test names every value, and says HOLE for one the run or a
 * dependency decides.
 */
export function fill(template, values = {}) {
  const unnamed = unfilled([template], values);
  assert.ok(
    unnamed.length === 0,
    `${JSON.stringify(template)} holds the placeholder(s) ${unnamed.map((name) => `{${name}}`).join(', ')} that ${JSON.stringify(values)} gives no value for: give each its value, or ${HOLE} where the run or a dependency decides it`,
  );
  return rendered(template, values);
}

/**
 * `template` with each `{name}` placeholder `values[name]`, and every other
 * one `other`: HOLE for a refusal whose values no test knows. Text the
 * renderer does not read as a placeholder (`{Path}`, `{value:?}`) stays as
 * written.
 */
export function fillWith(template, values, other) {
  return parts(template)
    .map((part) => {
      // fallback: no value stands in here: every part `parts` returns holds exactly one of these fields, so the chain picks the one that part holds.
      if (part.placeholder === undefined) return part.text ?? part.malformed ?? part.unclosed ?? part.unopened;
      return Object.prototype.hasOwnProperty.call(values, part.placeholder) ? String(values[part.placeholder]) : other;
    })
    .join('');
}

/**
 * The value a whole JSON record expects where the run, a dependency, the
 * system or the clock says it (an id drawn, a moment, a provider's word):
 * `value` itself when it is of the JSON `kind` (`null`, `boolean`, `number`,
 * `string`, `array`, `object`), else a text naming both kinds, so the record
 * compared whole fails there.
 */
export function hole(value, kind) {
  let found = typeof value;
  if (value === null) found = 'null';
  else if (Array.isArray(value)) found = 'array';
  return found === kind ? value : `${HOLE}: a ${kind} expected, a ${found} found`;
}
