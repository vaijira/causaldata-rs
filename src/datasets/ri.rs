//! Simulated data from Causal Inference: The Mixtape
//!
//! This simulated data allows for a quick and easy calculation of a p-value
//! using randomization inference. This data is used in the Potential Outcomes
//! Causal Model chapter of Causal Inference: The Mixtape by Cunningham.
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
//!     Number of observations - 8
//!     Number of variables - 5
//!     Variables name definitions::
//!             name - Fictional Name
//!             d - Treatment
//!             y - Outcome
//!             y0 - Outcome if Untreated
//!             y1 - Outcome if Treated
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/ri/ri.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "ri";
/// One-line title.
pub const TITLE: &str = r#"Simulated data from Causal Inference: The Mixtape"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cunningham, S. 2021"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cunningham. 2021. Causal Inference: The Mixtape. Yale Press. https://mixtape.scunning.com/index.html."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"A simple simulated data set for calculating p-values."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This simulated data allows for a quick and easy calculation of a p-value using randomization inference. This data is used in the Potential Outcomes Causal Model chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 8
    Number of variables - 5
    Variables name definitions::
            name - Fictional Name
            d - Treatment
            y - Outcome
            y0 - Outcome if Untreated
            y1 - Outcome if Treated"#;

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

/// Load `ri` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `ri` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
