//! Readers that turn the embedded data files into Polars frames.
//!
//! The bytes themselves are synced from the upstream `causaldata` Python
//! package into `data/` by `cargo xtask sync` and embedded by each generated
//! module in [`crate::datasets`] with `include_bytes!`.

pub mod csv;
pub mod stata;
