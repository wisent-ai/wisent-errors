// What `causeOf` says of a caught value: the message and every cause under
// it once, a value that is no Error as text, and a chain that loops ending; an
// object JSON cannot say as it is, and an empty message, said without a throw
// or an empty sentence.
//
//   node --test tests/cause/of.mjs
import assert from 'node:assert/strict';
import { networkInterfaces } from 'node:os';
import { test } from 'node:test';

// This machine's IPv4 loopback address, as its interfaces name it: the address a refused connection names.
const internal = Object.values(networkInterfaces()).flat().find((each) => each.internal && each.family === 'IPv4');
if (internal === undefined) throw new Error('this machine names no internal IPv4 interface (os.networkInterfaces()), so there is no loopback address to name');
const LOOPBACK = internal.address;
import { causeOf } from '../../js/index.mjs';

function a_failed_fetch_names_the_cause_its_message_leaves_out() {
  const refused = Object.assign(new Error(`connect ECONNREFUSED ${LOOPBACK}:5432`), { code: 'ECONNREFUSED' });
  const failed = new TypeError('fetch failed', { cause: refused });
  assert.equal(causeOf(failed), `fetch failed: connect ECONNREFUSED ${LOOPBACK}:5432`);
}

function a_cause_its_message_already_says_is_said_once() {
  const inner = new Error('disk full');
  const outer = new Error('writing state.json: disk full', { cause: inner });
  assert.equal(causeOf(outer), 'writing state.json: disk full');
}

function a_value_that_is_no_error_is_said_as_text() {
  assert.equal(causeOf({ message: 'JWT expired', code: 'PGRST301' }), '{"message":"JWT expired","code":"PGRST301"}');
  assert.equal(causeOf('no answer'), 'no answer');
  assert.equal(causeOf(undefined), 'undefined');
  // https://www.rfc-editor.org/rfc/rfc9110.html#section-15.6.4
  assert.equal(causeOf(new Error('refused', { cause: { status: 503 } })), 'refused: {"status":503}');
}

function a_chain_that_comes_back_to_itself_ends() {
  const first = new Error('first');
  const second = new Error('second', { cause: first });
  first.cause = second;
  assert.equal(causeOf(first), 'first: second');
}

function an_object_that_holds_itself_or_a_bigint_is_said_without_a_throw() {
  const row = { id: 7n, table: 'orders' };
  row.self = row;
  assert.equal(causeOf(row), '{"id":"7","table":"orders","self":"[Circular]"}');
  const shared = { status: 503 };
  assert.equal(causeOf({ first: shared, second: shared }), '{"first":{"status":503},"second":{"status":503}}');
}

function an_empty_message_says_no_empty_sentence() {
  assert.equal(causeOf(new Error('', { cause: new Error('disk full') })), 'disk full');
  assert.equal(causeOf(new TypeError('')), 'TypeError');
  assert.equal(causeOf(new Error('waited: no answer', { cause: 'no answer' })), 'waited: no answer');
}

// The cases below pin what the copies causeOf replaced said, so every product
// that dropped its own copy for this one says each failure as it did.

function a_chain_of_three_is_said_outermost_first() {
  const reset = Object.assign(new Error('read ECONNRESET'), { code: 'ECONNRESET' });
  const socket = new Error('other side closed', { cause: reset });
  const fetched = new TypeError('fetch failed', { cause: socket });
  assert.equal(causeOf(fetched), 'fetch failed: other side closed: read ECONNRESET');
}

function two_causes_saying_the_same_are_said_once() {
  const inner = new Error('permission denied');
  const middle = new Error('permission denied', { cause: inner });
  const outer = new Error('writing ~/.config/x/sources-share.json', { cause: middle });
  assert.equal(causeOf(outer), 'writing ~/.config/x/sources-share.json: permission denied');
}

function a_cause_that_is_no_error_ends_the_chain_even_when_it_holds_one() {
  // A PostgREST error answered inside an Error's cause: its JSON is said, and
  // the `cause` it carries is part of that JSON, not walked as another link.
  const answered = { message: 'JWT expired', code: 'PGRST301', cause: { hint: 'refresh' } };
  assert.equal(
    causeOf(new Error('reading profiles', { cause: answered })),
    'reading profiles: {"message":"JWT expired","code":"PGRST301","cause":{"hint":"refresh"}}',
  );
}

function a_null_or_absent_cause_adds_nothing() {
  assert.equal(causeOf(new Error('stopped', { cause: null })), 'stopped');
  assert.equal(causeOf(new Error('stopped', { cause: undefined })), 'stopped');
  assert.equal(causeOf(new Error('stopped')), 'stopped');
}

function primitives_are_said_as_javascript_says_them() {
  assert.equal(causeOf(null), 'null');
  assert.equal(causeOf(42), '42');
  assert.equal(causeOf(false), 'false');
  assert.equal(causeOf(Symbol('closed')), 'Symbol(closed)');
  assert.equal(causeOf(12n), '12');
  assert.equal(causeOf(''), '');
}

function an_object_json_says_nothing_of_is_said_as_javascript_says_it() {
  // JSON.stringify answers undefined for a function, never a throw.
  assert.equal(causeOf(function stop() {}), 'function stop() {}');
  // An object's own toJSON is how it says itself.
  assert.equal(causeOf({ toJSON: () => ({ status: 401 }) }), '{"status":401}');
  assert.equal(causeOf([1, 'two']), '[1,"two"]');
}

function an_aggregate_error_is_said_by_its_message_or_its_name() {
  const both = new AggregateError([new Error('first'), new Error('second')], 'every mirror refused');
  assert.equal(causeOf(both), 'every mirror refused');
  assert.equal(causeOf(new AggregateError([new Error('first')])), 'AggregateError');
}

function a_cause_a_later_message_contains_is_not_said_again() {
  // The outer sentence already holds the inner one whole: it is not repeated.
  const inner = new Error('ENOENT');
  const outer = new Error("open '/tmp/a': ENOENT: no such file", { cause: inner });
  assert.equal(causeOf(outer), "open '/tmp/a': ENOENT: no such file");
  // A cause holding the outer sentence is said: only text already said is left out.
  const wider = new Error('disk full while writing state.json');
  assert.equal(causeOf(new Error('disk full', { cause: wider })), 'disk full: disk full while writing state.json');
}

function a_loop_through_a_value_that_is_no_error_ends() {
  const looped = new Error('outer');
  const holder = { reason: 'held' };
  looped.cause = holder;
  holder.self = holder;
  assert.equal(causeOf(looped), 'outer: {"reason":"held","self":"[Circular]"}');
}

function an_error_with_a_message_getter_that_is_empty_is_said_by_its_name() {
  class Quiet extends Error {
    get message() {
      return '';
    }
  }
  Object.defineProperty(Quiet.prototype, 'name', { value: 'Quiet' });
  assert.equal(causeOf(new Quiet()), 'Quiet');
}

test('cause_of_says_each_cause_once_and_never_throws', async () => {
  await a_failed_fetch_names_the_cause_its_message_leaves_out();
  await a_cause_its_message_already_says_is_said_once();
  await a_value_that_is_no_error_is_said_as_text();
  await a_chain_that_comes_back_to_itself_ends();
  await an_object_that_holds_itself_or_a_bigint_is_said_without_a_throw();
  await an_empty_message_says_no_empty_sentence();
  await a_chain_of_three_is_said_outermost_first();
  await two_causes_saying_the_same_are_said_once();
  await a_cause_that_is_no_error_ends_the_chain_even_when_it_holds_one();
  await a_null_or_absent_cause_adds_nothing();
  await primitives_are_said_as_javascript_says_them();
  await an_object_json_says_nothing_of_is_said_as_javascript_says_it();
  await an_aggregate_error_is_said_by_its_message_or_its_name();
  await a_cause_a_later_message_contains_is_not_said_again();
  await a_loop_through_a_value_that_is_no_error_ends();
  await an_error_with_a_message_getter_that_is_empty_is_said_by_its_name();
});
