//! Data from the sinking of the Titanic
//!
//! This data comes from the sinking of the Titanic, and can be used to look at
//! survival by different demographic characteristics. This data is used in the
//! Matching and Subclassification chapter of Causal Inference: The Mixtape by
//! Cunningham.
//!
//! # Source
//!
//! British Board of Trade (1990), Report on the Loss of the ‘Titanic’ (S.S.).
//! British Board of Trade Inquiry Report (reprint). Gloucester, UK: Allan
//! Sutton Publishing.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 2201
//!     Number of variables - 4
//!     Variables name definitions::
//!             class - Class (ticket)
//!             age - Child vs. adult
//!             sex - Gender (0 = woman, 1 = man)
//!             survived - Survived the sinking
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/titanic/titanic.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "titanic";
/// One-line title.
pub const TITLE: &str = r#"Data from the sinking of the Titanic"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Public domain"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"British Board of Trade (1990), Report on the Loss of the ‘Titanic’ (S.S.). British Board of Trade Inquiry Report (reprint). Gloucester, UK: Allan Sutton Publishing."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from the sinking of the Titanic"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data comes from the sinking of the Titanic, and can be used to look at survival by different demographic characteristics. This data is used in the Matching and Subclassification chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 2201
    Number of variables - 4
    Variables name definitions::
            class - Class (ticket)
            age - Child vs. adult
            sex - Gender (0 = woman, 1 = man)
            survived - Survived the sinking"#;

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

/// Load `titanic` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `titanic` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
