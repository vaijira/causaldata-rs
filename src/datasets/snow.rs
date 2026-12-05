//! Data from John Snow's 1855 study of the cause of cholera
//!
//! A subset of the aggregated death rate data from Snow's legendary study of
//! the source of the London Cholera outbreak. This data is used in the
//! Difference-in-Differences chapter in The Effect by Huntington-Klein.
//!
//! # Source
//!
//! Snow, John. 1855. 'On the Mode of Communication of Cholera'. John
//! Churchill."
//!
//! Coleman, Thomas. 2019. 'Causality in the time of cholera: John Snow as a
//! prototype for causal inference.' SSRN 3262234."
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 4
//!     Number of variables - 4
//!     Variables name definitions::
//!             year - Year
//!             supplier - Water pump supplier
//!             treatment - Status of water pump
//!             deathrate - Deaths per 10k 1851 population
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/snow/snow.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "snow";
/// One-line title.
pub const TITLE: &str = r#"Data from John Snow's 1855 study of the cause of cholera"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Thornton (2008)"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Snow, John. 1855. 'On the Mode of Communication of Cholera'. John Churchill."
Coleman, Thomas. 2019. 'Causality in the time of cholera: John Snow as a prototype for causal inference.' SSRN 3262234.""#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from John Snow's 1855 study of the cause of cholera"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"A subset of the aggregated death rate data from Snow's legendary study of the source of the London Cholera outbreak. This data is used in the Difference-in-Differences chapter in The Effect by Huntington-Klein."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 4
    Number of variables - 4
    Variables name definitions::
            year - Year
            supplier - Water pump supplier
            treatment - Status of water pump
            deathrate - Deaths per 10k 1851 population"#;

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

/// Load `snow` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `snow` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
