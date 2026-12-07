// `@wisent/errors/testing`: a text held whole to a template whose holes owe a
// character and whose maybes owe none, every value of a template named, each
// line matched once, and a record's hole keeping a value of its kind, as the
// Rust crate's `testing` module holds them (tests/testing/main.rs).
//
//   node --test tests/testing/whole.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { HOLE, assertWhole, eachOnce, fill, fillWith, hole, whole } from '../../js/testing/index.mjs';

function a_hole_owes_a_character_and_a_maybe_none() {
  assert.equal(whole('removing {hole}: done', 'removing : done'), false, 'a hole stands for at least one character');
  assert.equal(whole('removing {maybe}: done', 'removing : done'), true);
  assert.equal(whole('removing {maybe}: done', 'removing the cache: done'), true);
  // Words a hole takes may hold what follows it: every placing is tried.
  assert.equal(whole('{hole}; fix: {hole}', 'a; fix: b; fix: c'), true);
  assert.equal(whole('{hole}x{hole}', 'xxa'), true);
  assert.equal(whole('łódź {hole} ż', 'łódź ó ż'), true);
  assert.equal(whole('{hole}', ''), false);
  assert.equal(whole('done', 'done\n'), false, 'the text ends where the template ends');
  assert.equal(whole('done', 'not done'), false, 'the text starts where the template starts');
  assertWhole('reading {hole} at line {hole}', 'reading a.json at line 3');
  assert.throws(() => assertWhole('reading {hole}', 'writing a.json', 'the log line'), (error) => error.message.startsWith('the log line is not, whole,\nreading {hole}\n') && error.message.endsWith('\nwriting a.json'));
}

function every_value_of_a_template_is_named() {
  const template = 'removing {path}: {error}; observed: {path} is {state}';
  assert.equal(fill(template, { path: '/a', error: HOLE, state: 'a file' }), 'removing /a: {hole}; observed: /a is a file');
  assert.throws(() => fill(template, { path: '/a' }), (error) => error.message.includes('{error}, {state}'));
  assert.equal(fillWith(template, { path: '/a' }, HOLE), 'removing /a: {hole}; observed: /a is {hole}');
  assert.equal(fillWith('reading {path} as {Path} or {value:?}', {}, HOLE), 'reading {hole} as {Path} or {value:?}');
}

function each_line_is_matched_once() {
  // The first line fits both templates; only giving it to the second leaves each a line.
  assert.equal(eachOnce(['{hole}', 'a'], ['a', 'b']), true);
  assert.equal(eachOnce(['a', 'a'], ['a', 'b']), false);
  assert.equal(eachOnce(['a'], ['a', 'a']), false, 'a line no template matches is refused');
  assert.equal(eachOnce(['a', 'b'], ['a']), false, 'a template no line matches is refused');
}

function a_hole_of_a_record_keeps_a_value_of_its_kind() {
  assert.equal(hole('4f2a', 'string'), '4f2a');
  assert.equal(hole(null, 'string'), '{hole}: a string expected, a null found');
  assert.equal(hole([], 'object'), '{hole}: a object expected, a array found');
}

test('testing holds each text whole and names every value', () => {
  a_hole_owes_a_character_and_a_maybe_none();
  every_value_of_a_template_is_named();
  each_line_is_matched_once();
  a_hole_of_a_record_keeps_a_value_of_its_kind();
});
