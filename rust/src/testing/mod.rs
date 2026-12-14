//! What a product's tests hold its words to, behind the `testing` feature a
//! product compiles for its tests only.
//!
//! A refusal is held whole to the cause the built program declares: its
//! `errors list --json` is read once per test process ([`declared_causes`]),
//! a test names the cause it expects ([`Declared`]) and the values it knows,
//! and the refusal must be that cause's envelope, its sentence and its fix
//! from the first character to the last ([`answered_as`], [`refused_whole`]).
//! Words the test cannot know (an operating system's error, a moment, an id a
//! dependency draws) are written [`HOLE`] in the template, which stands for at
//! least one character; [`MAYBE`] stands for words a dependency may or may
//! not put around the product's own.
//!
//! Every value a declaration's placeholder takes is named by the test:
//! [`fill`] refuses a template with a placeholder the values leave out, so a
//! value the test forgot never turns into a hole that matches anything. A
//! test that means a hole says [`HOLE`] for that value; [`fill_with`] makes
//! every unnamed placeholder one, for a refusal whose values no test knows
//! ([`answered_whole`]).

mod declared;
mod refusals;
mod whole;

pub use declared::{declared_causes, declared_causes_with_args, listed, named, Cause, Declared};
pub use refusals::{answered_as, answered_whole, held, refusal_template, refused_by, refused_whole};
pub use whole::{assert_whole, each_once, fill, fill_with, hole, whole, HOLE, MAYBE};
