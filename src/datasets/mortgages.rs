//! Data from Fetter (2013)
//!
//! The mortgages data contains data from Fetter (2015) on home ownership rates
//! by men, focusing on whether they were born at the right time to be eligible
//! for mortgage subsidies based on their military service. This data was used
//! in the Regression Discontinuity chapter of The Effect.
//!
//! # Source
//!
//! Fetter, D.K., 2013. How do mortgage subsidies affect home ownership?
//! Evidence from the mid-century GI bills. American Economic Journal: Economic
//! Policy, 5(2), pp.111-47.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 214144
//!     Number of variables - 6
//!     Variables name definitions::
//!             bpl - Birth State
//!             qob - Quarter of birth
//!             nonwhite - White/nonwhite race indicator. 1 = Nonwhite
//!             vet_wwko - Veteran of either the Korean war or World War II
//!             home_ownership - Owns a home
//!             qob_minus_kw - Quarter of birth centered on eligibility for mortgage subsidy (0+ = eligible)
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/mortgages/fetter_mortgages.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "mortgages";
/// One-line title.
pub const TITLE: &str = r#"Data from Fetter (2013)"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Fetter, D.K., 2013"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Fetter, D.K., 2013. How do mortgage subsidies affect home ownership? Evidence from the mid-century GI bills. American Economic Journal: Economic Policy, 5(2), pp.111-47."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from Fetter (2013)"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The mortgages data contains data from Fetter (2015) on home ownership rates by men, focusing on whether they were born at the right time to be eligible for mortgage subsidies based on their military service. This data was used in the Regression Discontinuity chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 214144
    Number of variables - 6
    Variables name definitions::
            bpl - Birth State
            qob - Quarter of birth
            nonwhite - White/nonwhite race indicator. 1 = Nonwhite
            vet_wwko - Veteran of either the Korean war or World War II
            home_ownership - Owns a home
            qob_minus_kw - Quarter of birth centered on eligibility for mortgage subsidy (0+ = eligible)"#;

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

/// Load `mortgages` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `mortgages` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
