//! Data from HIV information experiment in Thornton (2008)
//!
//! This data comes from an experiment in Malawi looking at whether cash
//! incentives could encourage people to learn the results of their HIV tests.
//! This data is used in the Potential Outcomes Causal Model chapter of Causal
//! Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Thornton, Rebecca L. 2008. 'The Demand for, and Impact of, Learning Hiv
//! Status.' American Economic Review 98 (5): 1829–63.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 4820
//!     Number of variables - 7
//!     Variables name definitions::
//!             villnum - Village ID
//!             got - Got HIV results
//!             distvct - Distance in kilometers
//!             tinc - Total incentive
//!             any - Received any incentive
//!             age - Age
//!             hiv2004 - HIV results
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/thornton_hiv/thornton_hiv.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "thornton_hiv";
/// One-line title.
pub const TITLE: &str = r#"Data from HIV information experiment in Thornton (2008)"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Thornton (2008)"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Thornton, Rebecca L. 2008. 'The Demand for, and Impact of, Learning Hiv Status.' American Economic Review 98 (5): 1829–63."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from an experiment about learning HIV test results."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data comes from an experiment in Malawi looking at whether cash incentives could encourage people to learn the results of their HIV tests. This data is used in the Potential Outcomes Causal Model chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 4820
    Number of variables - 7
    Variables name definitions::
            villnum - Village ID
            got - Got HIV results
            distvct - Distance in kilometers
            tinc - Total incentive
            any - Received any incentive
            age - Age
            hiv2004 - HIV results"#;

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

/// Load `thornton_hiv` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `thornton_hiv` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
