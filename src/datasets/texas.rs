//! Data on prison capacity expansion in Texas
//!
//! This data looks at the massive expansion in prison capacity in Texas that
//! occurred in 1993 under Governor Ann Richards, and the effect of that
//! expansion on the number of Black men in prison. This data is used in the
//! Synthetic Control chapter of Causal Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Cunningham and Kang. 2019. “Studying the Effect of Incarceration Shocks to
//! Drug Markets.” Unpublished manuscript.
//! <http://www.scunning.com/files/mass_incarceration_and_drug_abuse.pdf>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 816
//!     Number of variables - 12
//!     Variables name definitions::
//!             statefip - State FIPS code
//!             year - Year
//!             bmprison - Number of Black men in prison
//!             wmprison - Number of White men in prison
//!             alcohol - Alcohol consumption per capita
//!             income - Median income
//!             ur - Unemployment rate
//!             poverty - Poverty rate
//!             black - Percentage of the population that is Black
//!             perc1519 - Percentage of the population that is age 15-19
//!             aidscapita - AIDS mortality per 100,000 in t
//!             state - State name
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/texas/texas.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "texas";
/// One-line title.
pub const TITLE: &str = r#"Data on prison capacity expansion in Texas"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cunningham and Kang"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cunningham and Kang. 2019. “Studying the Effect of Incarceration Shocks to Drug Markets.” Unpublished manuscript. http://www.scunning.com/files/mass_incarceration_and_drug_abuse.pdf"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on prison capacity expansion in Texas"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data looks at the massive expansion in prison capacity in Texas that occurred in 1993 under Governor Ann Richards, and the effect of that expansion on the number of Black men in prison. This data is used in the Synthetic Control chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 816
    Number of variables - 12
    Variables name definitions::
            statefip - State FIPS code
            year - Year
            bmprison - Number of Black men in prison
            wmprison - Number of White men in prison
            alcohol - Alcohol consumption per capita
            income - Median income
            ur - Unemployment rate
            poverty - Poverty rate
            black - Percentage of the population that is Black
            perc1519 - Percentage of the population that is age 15-19
            aidscapita - AIDS mortality per 100,000 in t
            state - State name"#;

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

/// Load `texas` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `texas` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
