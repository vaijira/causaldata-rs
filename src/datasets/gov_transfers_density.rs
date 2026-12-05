//! Data from Manacorda, Miguel, and Vigorito (2011) for Density Testing
//!
//! The gov_transfers_density data contains data from Manacorda, Miguel, and
//! Vigorito (2011) on government transfer program that was administered based
//! on an income cutoff. As opposed to the gov_transfers data set, this data set
//! only contains income information, but has a wider range of it, for use with
//! density discontinuity tests. This data was used in the Regression
//! Discontinuity chapter of The Effect.
//!
//! # Source
//!
//! Manacorda, M., Miguel, E. and Vigorito, A., 2011. Government transfers and
//! political support. American Economic Journal: Applied Economics, 3(3),
//! pp.1-28.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 52549
//!     Number of variables - 1
//!     Variables name definitions::
//!             Income_Centered - Income measure, centered around program cutoff (negative value = eligible)
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] =
    include_bytes!("../../data/gov_transfers_density/Government_Transfers_McCrary.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "gov_transfers_density";
/// One-line title.
pub const TITLE: &str = r#"Data from Manacorda, Miguel, and Vigorito (2011) for Density Testing"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Manacorda, M., Miguel, E. and Vigorito, A., 2011"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Manacorda, M., Miguel, E. and Vigorito, A., 2011. Government transfers and political support. American Economic Journal: Applied Economics, 3(3), pp.1-28."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from Manacorda, Miguel, and Vigorito (2011)"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The gov_transfers_density data contains data from Manacorda, Miguel, and Vigorito (2011) on government transfer program that was administered based on an income cutoff. As opposed to the gov_transfers data set, this data set only contains income information, but has a wider range of it, for use with density discontinuity tests. This data was used in the Regression Discontinuity chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 52549
    Number of variables - 1
    Variables name definitions::
            Income_Centered - Income measure, centered around program cutoff (negative value = eligible)"#;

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

/// Load `gov_transfers_density` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `gov_transfers_density` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
