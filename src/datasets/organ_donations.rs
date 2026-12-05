//! Data from Kessler and Roth (2014)
//!
//! The organ_donation data contains data from Kessler and Roth (2014) on organ
//! donation rates by state and quarter. The state of California enacted an
//! active-choice phrasing for their organ donation sign-up questoin in Q32011.
//! The only states included in the data are California and those that can serve
//! as valid controls; see Kessler and Roth (2014). This data set is used in the
//! Difference-in-Differences chapter of The Effect.
//!
//! # Source
//!
//! Kessler, J.B. and Roth, A.E., 2014. Don't take 'no' for an answer: An
//! experiment with actual organ donor registrations. National Bureau of
//! Economic Research working paper No. 20378.
//! <https://www.nber.org/papers/w20378>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 162
//!     Number of variables - 3
//!     Variables name definitions::
//!             bpl - Birth State
//!             State - The state, where California is the Treated group
//!             Quarter - Quarter of observation, in "Q"QYYYY format
//!             Rate - Organ donation rate
//!             Quarter_Num - Quarter of observation in numerical format. 1 = Quarter 4, 2010
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/organ_donations/organ_donation.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "organ_donations";
/// One-line title.
pub const TITLE: &str = r#"Data from Kessler and Roth (2014)"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Kessler and Roth (2014)"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Kessler, J.B. and Roth, A.E., 2014. Don't take 'no' for an answer: An experiment with actual organ donor registrations. National Bureau of Economic Research working paper No. 20378. https://www.nber.org/papers/w20378"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from Kessler and Roth (2014)"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The organ_donation data contains data from Kessler and Roth (2014) on organ donation rates by state and quarter. The state of California enacted an active-choice phrasing for their organ donation sign-up questoin in Q32011. The only states included in the data are California and those that can serve as valid controls; see Kessler and Roth (2014). This data set is used in the Difference-in-Differences chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 162
    Number of variables - 3
    Variables name definitions::
            bpl - Birth State
            State - The state, where California is the Treated group
            Quarter - Quarter of observation, in "Q"QYYYY format
            Rate - Organ donation rate
            Quarter_Num - Quarter of observation in numerical format. 1 = Quarter 4, 2010"#;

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

/// Load `organ_donations` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::transforms::organ_donations(crate::io::csv::read_csv(DATA)?)
}

/// Load `organ_donations` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
