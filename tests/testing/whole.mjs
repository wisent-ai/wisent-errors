// js/testing/index.mjs, the module a product's tests hold their words to: a
// text held whole to a template whose holes owe a character and whose maybes
// owe none, every value of a template named, each line matched once, and a
// record's hole keeping a value of its kind, as the Rust library's `testing`
// module holds them (tests/testing/main.rs). One test per function and its
// story; each refusal is held as its whole sentence.
//
//   node --test tests/testing/whole.mjs
import assert from 'node:assert/strict';
import { test } from 'node:test';

import { HOLE, MAYBE, assertWhole, eachOnce, fill, fillWith, hole, whole } from '../../js/testing/index.mjs';

test('whole_holds_a_text_to_its_template_a_hole_owing_a_character_and_a_maybe_none', () => {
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
});

test('assert_whole_passes_a_whole_text_and_refuses_another_naming_both', () => {
  assertWhole('reading {hole} at line {hole}', 'reading a.json at line 3');
  assert.throws(() => assertWhole('reading {hole}', 'writing a.json', 'the log line'), {
    message: `the log line is not, whole,\nreading {hole}\n(each ${HOLE} one or more characters and each ${MAYBE} any run of the words of the run, a dependency, the system or the clock); it is:\nwriting a.json`,
  });
});

test('fill_names_every_value_and_refuses_a_template_value_left_out', () => {
  const template = 'removing {path}: {error}; observed: {path} is {state}';
  assert.equal(fill(template, { path: '/a', error: HOLE, state: 'a file' }), 'removing /a: {hole}; observed: /a is a file');
  assert.throws(() => fill(template, { path: '/a' }), {
    message: `"removing {path}: {error}; observed: {path} is {state}" holds the placeholder(s) {error}, {state} that {"path":"/a"} gives no value for: give each its value, or ${HOLE} where the run or a dependency decides it`,
  });
});

test('fill_with_gives_every_value_left_out_the_stand_in_and_keeps_what_is_no_placeholder', () => {
  const template = 'removing {path}: {error}; observed: {path} is {state}';
  assert.equal(fillWith(template, { path: '/a' }, HOLE), 'removing /a: {hole}; observed: /a is {hole}');
  assert.equal(fillWith('reading {path} as {Path} or {value:?}', {}, HOLE), 'reading {hole} as {Path} or {value:?}');
});

test('each_once_matches_every_line_to_a_template_of_its_own', () => {
  // The first line fits both templates; only giving it to the second leaves each a line.
  assert.equal(eachOnce(['{hole}', 'a'], ['a', 'b']), true);
  assert.equal(eachOnce(['a', 'a'], ['a', 'b']), false);
  assert.equal(eachOnce(['a'], ['a', 'a']), false, 'a line no template matches is refused');
  assert.equal(eachOnce(['a', 'b'], ['a']), false, 'a template no line matches is refused');
});

test('hole_keeps_a_value_of_its_kind_and_names_both_kinds_otherwise', () => {
  assert.equal(hole('4f2a', 'string'), '4f2a');
  assert.equal(hole(null, 'string'), '{hole}: a string expected, a null found');
  assert.equal(hole([], 'object'), '{hole}: a object expected, a array found');
});
