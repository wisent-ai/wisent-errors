//! The names this crate's tests use. A test names the crate under test only
//! from here: the root of each test target includes this file once
//! (`#[path = "../support/names.rs"] mod names;`) and reaches the library as
//! `names::product::…` and its package name as `names::ID`. No test file
//! writes the crate's name, so a rename edits this one file and reaches every
//! test.
#![allow(dead_code, unused_imports)]

/// The crate under test, for a test that calls its declarations
/// (`names::product::…`): named here once, so no test file writes it.
pub use ::wisent_mcp as product;

/// The command-line crate a test declares the command line it serves with.
pub use ::argumenty as arguments;

/// The data crate a test reads the server's JSON answers with.
pub use ::dane as data;

/// The package's id in the plan, as a refusal or a message names it.
pub const ID: &str = "wisent-mcp";
