//! Data from the a close-elections regession discontinuity design
//!
//! This data comes from a close-elections regression discontinuity study from
//! Lee, Moretti, and Butler (2004). The design is intended to test convergence
//! and divergence in policy. Major effects of electing someone from a
//! particular party on policy outcomes *in a close race* indicates that the
//! victor does what they want. Small or null effects indicate that the electee
//! moderates their position towards their nearly-split electorate. This data is
//! used in the Regression Discontinuity chapter of Causal Inference: The
//! Mixtape by Cunningham.
//!
//! # Source
//!
//! Lee, David S., Enrico Moretti, and Matthew J. Butler. 2004. “Do Voters
//! Affect or Elect Policies: Evidence from the U.S. House.” Quarterly Journal
//! of Economics 119 (3): 807–59.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 13588
//!     Number of variables - 8
//!     Variables name definitions::
//!             state - ICPSR state code
//!             district - district code
//!             id - Election ID
//!             score - ADA voting score (higher = more liberal)
//!             year - Year of election
//!             demvoteshare - Democratic share of the vote
//!             democrat - Democratic victory
//!             lagdemocrat - Lagged Democratic victory
//!             lagdemvoteshare - Lagged democratic share of the vote
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/close_elections_lmb/close_elections_lmb.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "close_elections_lmb";
/// One-line title.
pub const TITLE: &str = r#"Data from the a close-elections regession discontinuity design"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Lee, Moretti, and Butler 2004"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Lee, David S., Enrico Moretti, and Matthew J. Butler. 2004. “Do Voters Affect or Elect Policies: Evidence from the U.S. House.” Quarterly Journal of Economics 119 (3): 807–59."#;
/// A one-sentence description.
pub const DESCRSHORT: &str =
    r#"A close-elections regression discontinuity study from Lee, Moretti, and Butler (2004)"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data comes from a close-elections regression discontinuity study from Lee, Moretti, and Butler (2004). The design is intended to test convergence and divergence in policy. Major effects of electing someone from a particular party on policy outcomes *in a close race* indicates that the victor does what they want. Small or null effects indicate that the electee moderates their position towards their nearly-split electorate. This data is used in the Regression Discontinuity chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 13588
    Number of variables - 8
    Variables name definitions::
            state - ICPSR state code
            district - district code
            id - Election ID
            score - ADA voting score (higher = more liberal)
            year - Year of election
            demvoteshare - Democratic share of the vote
            democrat - Democratic victory
            lagdemocrat - Lagged Democratic victory
            lagdemvoteshare - Lagged democratic share of the vote"#;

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

/// Load `close_elections_lmb` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `close_elections_lmb` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
