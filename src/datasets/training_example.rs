//! Simulated data from a job training program
//!
//! This simulated data, which is presented in the form of a full results,
//! table, is used to demonstrate a matching procedure. This data is used in the
//! Matching and Subclassification chapter of Causal Inference: The Mixtape by
//! Cunningham.
//!
//! # Source
//!
//! Cunningham. 2021. Causal Inference: The Mixtape. Yale Press.
//! <https://mixtape.scunning.com/index.html.>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 25
//!     Number of variables - 9
//!     Variables name definitions::
//!             unit_treat - Unit ID for treated observations
//!             age_treat - age for treated observations
//!             earnings_treat - earnings for treated observations
//!             unit_control - Unit ID for control observations
//!             age_control - age for control observations
//!             earnings_control - earnings for control observations
//!             unit_matched - Unit ID for matched controls
//!             age_matched - age for matched controls
//!             earnings_matched - earnings for matched controls
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/training_example/training_example.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "training_example";
/// One-line title.
pub const TITLE: &str = r#"Simulated data from a job training program"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cunningham (2021)"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cunningham. 2021. Causal Inference: The Mixtape. Yale Press. https://mixtape.scunning.com/index.html."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Simulated data from a job training program"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This simulated data, which is presented in the form of a full results, table, is used to demonstrate a matching procedure. This data is used in the Matching and Subclassification chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 25
    Number of variables - 9
    Variables name definitions::
            unit_treat - Unit ID for treated observations
            age_treat - age for treated observations
            earnings_treat - earnings for treated observations
            unit_control - Unit ID for control observations
            age_control - age for control observations
            earnings_control - earnings for control observations
            unit_matched - Unit ID for matched controls
            age_matched - age for matched controls
            earnings_matched - earnings for matched controls"#;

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

/// Load `training_example` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `training_example` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
