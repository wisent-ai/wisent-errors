//! The names this product's tests use, as `stado product name sync`
//! renders them from wisent-names.json into tests/support/names.rs. Edit the
//! template beside it; sync writes names.rs again after every rename.
//!
//! A test names its product, its program, its environment prefix, its state
//! directory, its binary and every product it reaches only from here. The
//! root of each test target includes this file once (`#[path =
//! "../support/names.rs"] mod names;`, the path from that root to this file),
//! since its macros are the crate's, and reads `crate::names::PROGRAM` and its
//! kind at run time, `crate::own_program!()` and its kind where the compiler
//! joins literals (`concat!`), and `crate::own_bin!()` for the program's path.
//! No test writes a product's name, names the product's own crate or hands
//! the compiler a name (`env!("KOMPILATOR_BIN_EXE_<program>")`): a rename
//! re-renders this one file and reaches every test.
#![allow(dead_code)]

/// The product's id in the catalog (`own.id`).
pub const ID: &str = crate::own_id!();
/// The product's display name (`own.name`), as prose writes it.
pub const NAME: &str = crate::own_name!();
/// The program's name (`own.program`), as every command line writes it.
pub const PROGRAM: &str = crate::own_program!();
/// The directory under the home or a workspace holding the product's state
/// (`own.state_directory`).
pub const STATE_DIRECTORY: &str = crate::own_state_directory!();
/// The prefix of every environment variable the product reads
/// (`own.environment_prefix`).
pub const ENVIRONMENT_PREFIX: &str = crate::own_environment_prefix!();
/// The product's site (`own.site`), with its scheme and no trailing slash.
pub const SITE: &str = crate::own_site!();
/// The product's site without its scheme (`own.address`).
pub const ADDRESS: &str = crate::own_address!();
/// The label of the product's service unit (`own.unit_label`).
pub const UNIT_LABEL: &str = crate::own_unit_label!();
/// The product's GitHub repository, `owner/name` (`own.owner_repository`).
pub const OWNER_REPOSITORY: &str = crate::own_owner_repository!();

/// The full name of the environment variable `suffix` names:
/// `variable("ATTACH_LOG")` is the prefix followed by `ATTACH_LOG`.
pub fn variable(suffix: &str) -> String {
    format!("{ENVIRONMENT_PREFIX}{suffix}")
}

/// `suffix` under the program's state directory, as the relative path
/// `<state directory>/<suffix>` a message names.
pub fn state_path(suffix: &str) -> String {
    format!("{STATE_DIRECTORY}/{suffix}")
}

/// The page `path` of the product's site, `<site>/<path>`.
pub fn page(path: &str) -> String {
    format!("{SITE}/{path}")
}

/// [`ID`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_id {
    () => {
        "stado"
    };
}

/// [`NAME`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_name {
    () => {
        "Stado"
    };
}

/// [`PROGRAM`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_program {
    () => {
        "stado"
    };
}

/// [`STATE_DIRECTORY`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_state_directory {
    () => {
        ".stado"
    };
}

/// [`ENVIRONMENT_PREFIX`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_environment_prefix {
    () => {
        "STADO_"
    };
}

/// [`SITE`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_site {
    () => {
        "https://stado.wisent.com"
    };
}

/// [`ADDRESS`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_address {
    () => {
        "stado.wisent.com"
    };
}

/// [`UNIT_LABEL`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_unit_label {
    () => {
        "com.wisent.stado"
    };
}

/// [`OWNER_REPOSITORY`] as a literal, for `concat!`.
#[macro_export]
macro_rules! own_owner_repository {
    () => {
        "wisent-ai/stado"
    };
}

// The names of the products the record relates (`products.<id>.*`), each a
// macro expanding to one literal, for text that names them: `concat!` in a
// `static` or a `const`, or a named argument of `format!`
// (`format!("{skarbiec} ...", skarbiec = crate::product_skarbiec_name!())`).

/// Brama's id (`products.brama.id`).
#[macro_export]
macro_rules! product_brama_id { () => { "brama" }; }
/// Brama's display name (`products.brama.name`).
#[macro_export]
macro_rules! product_brama_name { () => { "Brama" }; }
/// Brama's program (`products.brama.program`).
#[macro_export]
macro_rules! product_brama_program { () => { "brama" }; }
/// The prefix of Brama's environment variables (`products.brama.environment_prefix`).
#[macro_export]
macro_rules! product_brama_environment_prefix { () => { "BRAMA_" }; }
/// Brama's site (`products.brama.site`).
#[macro_export]
macro_rules! product_brama_site { () => { "https://brama.wisent.com" }; }
/// Brama's state directory (`products.brama.state_directory`).
#[macro_export]
macro_rules! product_brama_state_directory { () => { ".brama" }; }
/// The label of Brama's service unit (`products.brama.unit_label`).
#[macro_export]
macro_rules! product_brama_unit_label { () => { "com.wisent.brama" }; }

// The router under its role (`products.brama.*`), for a test that names it
// (`format!("{name}.dispatch", name = crate::product_router_name!())`).

/// The router's id (`products.brama.id`).
#[macro_export]
macro_rules! product_router_id { () => { "brama" }; }
/// The router's display name (`products.brama.name`).
#[macro_export]
macro_rules! product_router_name { () => { "Brama" }; }
/// The router's program (`products.brama.program`).
#[macro_export]
macro_rules! product_router_program { () => { "brama" }; }

/// Jeden's id (`products.jeden.id`).
#[macro_export]
macro_rules! product_jeden_id { () => { "jeden" }; }
/// Jeden's display name (`products.jeden.name`).
#[macro_export]
macro_rules! product_jeden_name { () => { "Jeden" }; }
/// Jeden's program (`products.jeden.program`).
#[macro_export]
macro_rules! product_jeden_program { () => { "jeden" }; }
/// The prefix of Jeden's environment variables (`products.jeden.environment_prefix`).
#[macro_export]
macro_rules! product_jeden_environment_prefix { () => { "JEDEN_" }; }
/// Jeden's site (`products.jeden.site`).
#[macro_export]
macro_rules! product_jeden_site { () => { "https://jeden.wisent.com" }; }
/// Jeden's state directory (`products.jeden.state_directory`).
#[macro_export]
macro_rules! product_jeden_state_directory { () => { ".jeden" }; }
/// The label of Jeden's service unit (`products.jeden.unit_label`).
#[macro_export]
macro_rules! product_jeden_unit_label { () => { "com.wisent.jeden" }; }

/// Oko's id (`products.oko.id`).
#[macro_export]
macro_rules! product_oko_id { () => { "oko" }; }
/// Oko's display name (`products.oko.name`).
#[macro_export]
macro_rules! product_oko_name { () => { "Oko" }; }
/// Oko's program (`products.oko.program`).
#[macro_export]
macro_rules! product_oko_program { () => { "oko" }; }
/// The prefix of Oko's environment variables (`products.oko.environment_prefix`).
#[macro_export]
macro_rules! product_oko_environment_prefix { () => { "OKO_" }; }
/// Oko's site (`products.oko.site`).
#[macro_export]
macro_rules! product_oko_site { () => { "https://oko.wisent.com" }; }
/// Oko's state directory (`products.oko.state_directory`).
#[macro_export]
macro_rules! product_oko_state_directory { () => { ".oko" }; }
/// The label of Oko's service unit (`products.oko.unit_label`).
#[macro_export]
macro_rules! product_oko_unit_label { () => { "com.wisent.oko" }; }

/// Skarbiec's id (`products.skarbiec.id`).
#[macro_export]
macro_rules! product_skarbiec_id { () => { "skarbiec" }; }
/// Skarbiec's display name (`products.skarbiec.name`).
#[macro_export]
macro_rules! product_skarbiec_name { () => { "Skarbiec" }; }
/// Skarbiec's program (`products.skarbiec.program`).
#[macro_export]
macro_rules! product_skarbiec_program { () => { "skarbiec" }; }
/// The prefix of Skarbiec's environment variables (`products.skarbiec.environment_prefix`).
#[macro_export]
macro_rules! product_skarbiec_environment_prefix { () => { "SKARBIEC_" }; }
/// Skarbiec's site (`products.skarbiec.site`).
#[macro_export]
macro_rules! product_skarbiec_site { () => { "https://skarbiec.wisent.com" }; }
/// Skarbiec's state directory (`products.skarbiec.state_directory`).
#[macro_export]
macro_rules! product_skarbiec_state_directory { () => { ".skarbiec" }; }
/// The label of Skarbiec's service unit (`products.skarbiec.unit_label`).
#[macro_export]
macro_rules! product_skarbiec_unit_label { () => { "com.wisent.skarbiec" }; }

/// Tama's id (`products.tama.id`).
#[macro_export]
macro_rules! product_tama_id { () => { "tama" }; }
/// Tama's display name (`products.tama.name`).
#[macro_export]
macro_rules! product_tama_name { () => { "Tama" }; }
/// Tama's program (`products.tama.program`).
#[macro_export]
macro_rules! product_tama_program { () => { "tama" }; }
/// The prefix of Tama's environment variables (`products.tama.environment_prefix`).
#[macro_export]
macro_rules! product_tama_environment_prefix { () => { "TAMA_" }; }
/// Tama's site (`products.tama.site`).
#[macro_export]
macro_rules! product_tama_site { () => { "https://tama.wisent.com" }; }
/// Tama's state directory (`products.tama.state_directory`).
#[macro_export]
macro_rules! product_tama_state_directory { () => { ".tama" }; }
/// The label of Tama's service unit (`products.tama.unit_label`).
#[macro_export]
macro_rules! product_tama_unit_label { () => { "com.wisent.tama" }; }

/// Weles's id (`products.weles.id`).
#[macro_export]
macro_rules! product_weles_id { () => { "weles" }; }
/// Weles's display name (`products.weles.name`).
#[macro_export]
macro_rules! product_weles_name { () => { "Weles" }; }
/// Weles's program (`products.weles.program`).
#[macro_export]
macro_rules! product_weles_program { () => { "weles" }; }
/// The prefix of Weles's environment variables (`products.weles.environment_prefix`).
#[macro_export]
macro_rules! product_weles_environment_prefix { () => { "WELES_" }; }
/// Weles's site (`products.weles.site`).
#[macro_export]
macro_rules! product_weles_site { () => { "https://weles.wisent.com" }; }
/// Weles's state directory (`products.weles.state_directory`).
#[macro_export]
macro_rules! product_weles_state_directory { () => { ".weles" }; }
/// The label of Weles's service unit (`products.weles.unit_label`).
#[macro_export]
macro_rules! product_weles_unit_label { () => { "com.wisent.weles" }; }

/// The path of a program as its test targets build it, for `Command::new`:
/// the product's own program (`own_bin!()`), or this repository's own
/// binary, which the catalog does not name (`own_bin!(wisent-errors)`).
#[macro_export]
macro_rules! own_bin {
    () => {
        env!("KOMPILATOR_BIN_EXE_stado")
    };
    (wisent-errors) => {
        env!("KOMPILATOR_BIN_EXE_wisent-errors")
    };
}

// This repository's own names, which the catalog does not name (it names no
// product for this library): its library crate, the ids its functionalities
// start with, its program and the environment variables its library reads.
// A test reaches each only from here, so a rename edits this one place.

/// The library crate this repository ships, whose API its tests drive.
pub use wisent_errors as library;
/// The id the library's own functionalities start with (`<id>.<area>.<step>`).
pub const LIBRARY_ID: &str = crate::library_id!();
/// The id the library's telemetry and support functionalities start with.
pub const TELEMETRY_ID: &str = crate::library_program!();
/// The library's own program, as its usage lines name it.
pub const LIBRARY_PROGRAM: &str = crate::library_program!();

#[macro_export]
macro_rules! library_id {
    () => { "wisent_errors" };
}

#[macro_export]
macro_rules! library_program {
    () => { "wisent-errors" };
}

// OWNER_REPOSITORY is the authority's, not the library's.
pub const LIBRARY_OWNER_REPOSITORY: &str = concat!("wisent-ai/", crate::library_program!());
pub fn library_doc(page: &str) -> String {
    format!("https://github.com/{LIBRARY_OWNER_REPOSITORY}/blob/main/docs/{page}.md")
}

pub fn cause_line(operation: &str, cause: &str, page: &str) -> String {
    let docs = library_doc(&format!("errors/{page}"));
    let anchor = operation.replace('.', "-");
    format!("cause: {operation}.{cause}; {docs}#{anchor}-{cause}")
}

pub const ARGUMENTS: &str = concat!(crate::library_id!(), ".command.arguments");
pub const PRODUCT_FILE: &str = concat!(crate::library_id!(), ".command.product");
pub const CHECK: &str = concat!(crate::library_id!(), ".command.check");
pub const READ_JSON: &str = concat!(crate::library_id!(), ".cli_output.read_json");
pub const PRINT: &str = concat!(crate::library_id!(), ".cli_output.print");
pub const DIAGNOSE: &str = concat!(crate::library_id!(), ".cli_output.diagnose");
pub const BUILD: &str = concat!(crate::library_id!(), ".envelope.build");
pub const CONSENT: &str = concat!(crate::library_program!(), ".telemetry.consent");
pub const RECORD: &str = concat!(crate::library_program!(), ".telemetry.record");
pub const STORE: &str = concat!(crate::library_program!(), ".telemetry.store");
pub const DELIVER: &str = concat!(crate::library_program!(), ".telemetry.deliver");
pub const EXPORT: &str = concat!(crate::library_program!(), ".telemetry.export");
pub const REPORT: &str = concat!(crate::library_program!(), ".support.report");
pub const STATUS: &str = concat!(crate::library_program!(), ".support.status");
pub const EXCHANGE: &str = concat!(crate::library_program!(), ".support.exchange");

pub const TELEMETRY_HOME: &str = concat!(crate::library_prefix!(), "TELEMETRY_HOME");
pub const COLLECTOR_URL: &str = concat!(crate::library_prefix!(), "TELEMETRY_COLLECTOR_URL");
pub const SUPPORT_URL: &str = concat!(crate::library_prefix!(), "SUPPORT_URL");
pub const PUBLIC_COLLECTOR: &str = "https://telemetry.wisent.com/api/analytics/mobile/collect";
pub const PUBLIC_SUPPORT: &str = "https://support.wisent.com/v1/public/reports";
pub const INVALID_COLLECTOR: &str = "http://collector.example.invalid/api/analytics/mobile/collect";
pub const INVALID_SUPPORT: &str = "http://support.example.invalid/v1/public/reports";

/// The sample product in the command-line guide, not the library itself.
pub const EXAMPLE_PRODUCT: &str = "example-product";
pub const EXAMPLE_APP: &str = "example-product-cli";

pub fn queue_warning_doc() -> String {
    format!("{}#{}-warning-queue-dropped", library_doc("command-line"), CONSENT.replace('.', "-"))
}

/// The prefix of the environment variables the library reads.
pub const LIBRARY_PREFIX: &str = crate::library_prefix!();

/// [`LIBRARY_PREFIX`] as a literal, for `concat!`: the library's variable
/// `SUPPORT_URL` is `concat!(crate::library_prefix!(), "SUPPORT_URL")`.
#[macro_export]
macro_rules! library_prefix {
    () => {
        "WISENT_"
    };
}
