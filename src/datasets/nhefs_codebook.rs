//! Variable Documentation for National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study
//!
//! nhefs_codebook is the codebook for nhefs and nhefs_complete.
//!
//! # Source
//!
//! wwwn.cdc.gov/nchs/nhanes/nhefs/
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 64
//!     Number of variables - 2
//!     Variables name definitions::
//!             variable - The variable being described
//!             description - The variable description
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/nhefs_codebook/nhefs_codebook.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "nhefs_codebook";
/// One-line title.
pub const TITLE: &str = r#"Variable Documentation for National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"CDC"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"wwwn.cdc.gov/nchs/nhanes/nhefs/"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Variable Documentation for National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"nhefs_codebook is the codebook for nhefs and nhefs_complete."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 64
    Number of variables - 2
    Variables name definitions::
            variable - The variable being described
            description - The variable description"#;

/// This data set as a registry entry, as found in [`crate::DATASETS`].
pub static DATASET: Dataset = Dataset {
    name: NAME,
    title: TITLE,
    copyright: COPYRIGHT,
    source: SOURCE,
    descr_short: DESCRSHORT,
    descr_long: DESCRLONG,
    note: NOTE,
    loader: load,
};

/// Load `nhefs_codebook` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `nhefs_codebook` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
