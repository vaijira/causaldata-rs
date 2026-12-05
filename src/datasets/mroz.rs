//! U.S. Women's Labor-Force Participation
//!
//! The observations, from the Panel Study of Income Dynamics (PSID), are
//! married women. This data set is a lightly edited version of the one found in
//! the carData package in R. It is used in the Describing Relationships chapter
//! of The Effect.
//!
//! # Source
//!
//! Mroz, T. A. (1987) The sensitivity of an empirical model of married women's
//! hours of work to economic and statistical assumptions. *Econometrica* 55,
//! 765-799.
//!
//! John Fox, Sanford Weisberg and Brad Price (2020). carData: Companion to
//! Applied Regression Data Sets. R package version 3.0-4.
//! <https://CRAN.R-project.org/package=carData>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 753
//!     Number of variables - 8
//!     Variables name definitions::
//!             lfp - Labor-force participation
//!             k5 - Number of children 5 years old or younger
//!             k618 - Number of children 6 to 17 years old
//!             age - Age in years
//!             wc - Wife attended college
//!             hc - Husband attended college
//!             lwg - Log expected wage rate. For women in the labor force, the actual wage rate; for women not in the labor force, an imputed value based on the regression of lwg on the other variables.
//!             inc - Family income exclusive of wife's income
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/Mroz/Mroz.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "Mroz";
/// One-line title.
pub const TITLE: &str = r#"U.S. Women's Labor-Force Participation"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Mroz, T. A. (1987)"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Mroz, T. A. (1987) The sensitivity of an empirical model of married women's hours of work to economic and statistical assumptions. *Econometrica* 55, 765-799.

John Fox, Sanford Weisberg and Brad Price (2020). carData: Companion to Applied Regression Data Sets. R package version 3.0-4. https://CRAN.R-project.org/package=carData"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from Mroz (1987)"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The observations, from the Panel Study of Income Dynamics (PSID), are married women. This data set is a lightly edited version of the one found in the carData package in R. It is used in the Describing Relationships chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 753
    Number of variables - 8
    Variables name definitions::
            lfp - Labor-force participation
            k5 - Number of children 5 years old or younger
            k618 - Number of children 6 to 17 years old
            age - Age in years
            wc - Wife attended college
            hc - Husband attended college
            lwg - Log expected wage rate. For women in the labor force, the actual wage rate; for women not in the labor force, an imputed value based on the regression of lwg on the other variables.
            inc - Family income exclusive of wife's income"#;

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

/// Load `Mroz` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::transforms::mroz(crate::io::csv::read_csv(DATA)?)
}

/// Load `Mroz` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
