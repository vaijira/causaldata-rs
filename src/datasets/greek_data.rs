//! Data from a fictional randomized heart transplant study
//!
//! greek_data is a fictional data set from Table 2.2 in Chapter 2 of Causal
//! Inference by Hernán and Robins. From the book: 'Table 2.2 shows the data
//! from our heart transplant randomized study. Besides data on treatment A (1
//! if the individual received a transplant, 0 otherwise) and outcome Y (1 if
//! the individual died, 0 otherwise), Table 2.2 also contains data on the
//! prognostic factor L (1 if the individual was in critical condition, 0
//! otherwise), which we measured before treatment was assigned.'
//!
//! # Source
//!
//! Hernán and Robins. Causal Inference.
//! <https://www.hsph.harvard.edu/miguel-hernan/causal-inference-book/>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 20
//!     Number of variables - 4
//!     Variables name definitions::
//!                 name - The name of a Greek god
//!                 l - A prognostic factor
//!                 a - The treatment, a heart transplant
//!                 y - The outcome, death
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/greek_data/greek_data.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "greek_data";
/// One-line title.
pub const TITLE: &str = r#"Data from a fictional randomized heart transplant study"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Hernán and Robins"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Hernán and Robins. Causal Inference. https://www.hsph.harvard.edu/miguel-hernan/causal-inference-book/"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from a fictional randomized heart transplant study"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"greek_data is a fictional data set from Table 2.2 in Chapter 2 of Causal Inference by Hernán and Robins. From the book: 'Table 2.2 shows the data from our heart transplant randomized study. Besides data on treatment A (1 if the individual received a transplant, 0 otherwise) and outcome Y (1 if the individual died, 0 otherwise), Table 2.2 also contains data on the prognostic factor L (1 if the individual was in critical condition, 0 otherwise), which we measured before treatment was assigned.'"#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 20
    Number of variables - 4
    Variables name definitions::
                name - The name of a Greek god
                l - A prognostic factor
                a - The treatment, a heart transplant
                y - The outcome, death"#;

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

/// Load `greek_data` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `greek_data` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
