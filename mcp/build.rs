//! The crate's build script: writes the `origin!` macro its sources use
//! from `origins.json` (`wisent_embed::build::write_origins`).

fn main() {
    wisent_embed::build::write_origins()
}
