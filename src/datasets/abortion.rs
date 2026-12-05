//! Data on abortion legalization and sexually transmitted infections
//!
//! This data looks at the effect of abortion legalization on the incidence of
//! gonnorhea among 15-19 year olds, as a measure of risky behavior. Treatment
//! is whether abortion is legalized at the time that the eventual 15-19 year
//! olds are born. This data is used in the Difference-in-Differences chapter of
//! Causal Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Cunningham, Scott, and Christopher Cornwell. 2013. “The Long-Run Effect of
//! Abortion on Sexually Transmitted Infections.” American Law and Economics
//! Review 15 (1): 381–407.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 19584
//!     Number of variables - 22
//!     Variables name definitions::
//!             fip - State FIPS code
//!             age - Age in years
//!             race - Race: 1 = white, 2 = black
//!             year - Year
//!             t - Year but on a different scale
//!             sex - Sex: 1 = male, 2 = female
//!             totpop - Total population
//!             ir - Incarcerated Males per 100,000
//!             crack - Crack index
//!             alcohol - Alcohol consumption per capita
//!             income - Real income per capita
//!             ur - State unemployment rate
//!             poverty - Poverty rate
//!             repeal - In a state with an early repeal of abortion prohibition
//!             acc - AIDS mortality per 100,000 cumulative in t, t-1, t-2, t-3
//!             wht - White Indicator
//!             male - Male Indicator
//!             lnr - Logged gonnorhea cases per 100,000 in 15-19 year olds
//!             younger - From the younger group
//!             fa - State-younger interaction
//!             pi - Parental involvement law in effect
//!             bf15 - Is a black female in the 15-19 age group
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/abortion/abortion.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "abortion";
/// One-line title.
pub const TITLE: &str = r#"Data on abortion legalization and sexually transmitted infections"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cunningham and Cornwell"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cunningham, Scott, and Christopher Cornwell. 2013. “The Long-Run Effect of Abortion on Sexually Transmitted Infections.” American Law and Economics Review 15 (1): 381–407."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on abortion legalization and sexually transmitted infections"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data looks at the effect of abortion legalization on the incidence of gonnorhea among 15-19 year olds, as a measure of risky behavior. Treatment is whether abortion is legalized at the time that the eventual 15-19 year olds are born. This data is used in the Difference-in-Differences chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 19584
    Number of variables - 22
    Variables name definitions::
            fip - State FIPS code
            age - Age in years
            race - Race: 1 = white, 2 = black
            year - Year
            t - Year but on a different scale
            sex - Sex: 1 = male, 2 = female
            totpop - Total population
            ir - Incarcerated Males per 100,000
            crack - Crack index
            alcohol - Alcohol consumption per capita
            income - Real income per capita
            ur - State unemployment rate
            poverty - Poverty rate
            repeal - In a state with an early repeal of abortion prohibition
            acc - AIDS mortality per 100,000 cumulative in t, t-1, t-2, t-3
            wht - White Indicator
            male - Male Indicator
            lnr - Logged gonnorhea cases per 100,000 in 15-19 year olds
            younger - From the younger group
            fa - State-younger interaction
            pi - Parental involvement law in effect
            bf15 - Is a black female in the 15-19 age group"#;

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

/// Load `abortion` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `abortion` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
