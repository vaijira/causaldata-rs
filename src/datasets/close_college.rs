//! Data from Card (1995) to estimate the effect of college education on earnings
//!
//! Data from the National Longitudinal Survey Young Men Cohort. This data is
//! used to estimate the effect of college education on earnings, using the
//! presence of a nearby (in-county) college as an instrument for college
//! attendance. This data is used in the Instrumental Variables chapter of
//! Causal Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Card, David. 1995. “Aspects of Labour Economics: Essays in Honour of John
//! Vanderkamp.” In. University of Toronto Press.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 3010
//!     Number of variables - 8
//!     Variables name definitions::
//!             lwage - Log wages
//!             educ - Years of education
//!             exper - Years of work experience
//!             black - Race: Black
//!             south - In the southern United States
//!             married - Is married
//!             smsa - In a Standard Metropolitan Statistical Area (urban)
//!             nearc4 - There is a four-year college in the county
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/close_college/close_college.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "close_college";
/// One-line title.
pub const TITLE: &str =
    r#"Data from Card (1995) to estimate the effect of college education on earnings"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Public domain"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Card, David. 1995. “Aspects of Labour Economics: Essays in Honour of John Vanderkamp.” In. University of Toronto Press."#;
/// A one-sentence description.
pub const DESCRSHORT: &str =
    r#"Data from Card (1995) to estimate the effect of college education on earnings"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"Data from the National Longitudinal Survey Young Men Cohort. This data is used to estimate the effect of college education on earnings, using the presence of a nearby (in-county) college as an instrument for college attendance. This data is used in the Instrumental Variables chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 3010
    Number of variables - 8
    Variables name definitions::
            lwage - Log wages
            educ - Years of education
            exper - Years of work experience
            black - Race: Black
            south - In the southern United States
            married - Is married
            smsa - In a Standard Metropolitan Statistical Area (urban)
            nearc4 - There is a four-year college in the county"#;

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

/// Load `close_college` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `close_college` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
