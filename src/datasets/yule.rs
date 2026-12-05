//! Data on 19th century English Poverty from Yule (1899)
//!
//! This data allows for a look at the correlation between poverty relief and
//! poverty rates in England in the 19th century. This data is used in the
//! Potential Outcomes Causal Model chapter of Causal Inference: The Mixtape by
//! Cunningham.
//!
//! # Source
//!
//! Yule, G. Udny. 1899. 'An Investigation into the Causes of Changes in
//! Pauperism in England, Chiefly During the Last Two Interensal Decades.'
//! Journal of Royal Statistical Society 62: 249–95.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 32
//!     Number of variables - 5
//!     Variables name definitions::
//!             location - Location in England
//!             paup - Pauperism Growth
//!             outrelief - Poverty Relief Growth
//!             old - Annual growth in aged population
//!             pop - Annual growth in population
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/yule/yule.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "yule";
/// One-line title.
pub const TITLE: &str = r#"Data on 19th century English Poverty from Yule (1899)"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Public domain"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Yule, G. Udny. 1899. 'An Investigation into the Causes of Changes in Pauperism in England, Chiefly During the Last Two Interensal Decades.' Journal of Royal Statistical Society 62: 249–95."#;
/// A one-sentence description.
pub const DESCRSHORT: &str =
    r#"Data on poverty and poverty relief in England in the 19th century."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data allows for a look at the correlation between poverty relief and poverty rates in England in the 19th century. This data is used in the Potential Outcomes Causal Model chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 32
    Number of variables - 5
    Variables name definitions::
            location - Location in England
            paup - Pauperism Growth
            outrelief - Poverty Relief Growth
            old - Annual growth in aged population
            pop - Annual growth in population"#;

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

/// Load `yule` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `yule` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
