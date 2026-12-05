//! Data on drug arrests in England and Wales from 2012 through 2015
//!
//! This data looks at differential sentencing rates for men and women
//! committing drug offenses between 2012 and 2015 in the Crown Court Sentencing
//! Survey, allowing for a set of controls for features that should impact
//! sentencing. This data is used in the Partial Identification chapter of The
//! Effect by Huntington-Klein.
//!
//! # Source
//!
//! Cheng, Cheng, and Mark Hoekstra. 2013. “Does Strengthening Self-Defense Law
//! Deter Crime or Escalate Violence? Evidence from Expansions to Castle
//! Doctrine.” Journal of Human Resources 48 (3): 821–54.
//!
//! Pina Sanchez, J., & Harris, L., 2020. “Sentencing gender? Investigating the
//! presence of gender disparities in Crown Court sentences.” Criminal Law
//! Review 2020 (1): 3-28.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 16973
//!     Number of variables - 45
//!     Variables name definitions:
//!             custody - Taken in to custody.
//!             male - Is a male
//!             first_offense - This is the first offense
//!             age - Age in ten-year bins
//!             offense - Offense type
//!             prev_convictions - Previous convictions, in bins of None, 1-3, 4-9, or 10+
//!             drg_class - Type of drug
//!             drg_culpability - Level of culpability for crime
//!             drg_increasing_x, drg_reducing_x - A set of indicators that should increase or reduce the likelihood of being taken into custody. See variable labels for specific definitions.
//!             popwt - Population weight
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/ccdrug/ccdrug.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "ccdrug";
/// One-line title.
pub const TITLE: &str = r#"Data on drug arrests in England and Wales from 2012 through 2015"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Crown Court"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cheng, Cheng, and Mark Hoekstra. 2013. “Does Strengthening Self-Defense Law Deter Crime or Escalate Violence? Evidence from Expansions to Castle Doctrine.” Journal of Human Resources 48 (3): 821–54.
Pina Sanchez, J., & Harris, L., 2020. “Sentencing gender? Investigating the presence of gender disparities in Crown Court sentences.” Criminal Law Review 2020 (1): 3-28."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on drug arrests in England and Wales from 2012 through 2015"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data looks at differential sentencing rates for men and women committing drug offenses between 2012 and 2015 in the Crown Court Sentencing Survey, allowing for a set of controls for features that should impact sentencing. This data is used in the Partial Identification chapter of The Effect by Huntington-Klein."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 16973
    Number of variables - 45
    Variables name definitions:
            custody - Taken in to custody.
            male - Is a male
            first_offense - This is the first offense
            age - Age in ten-year bins
            offense - Offense type
            prev_convictions - Previous convictions, in bins of None, 1-3, 4-9, or 10+
            drg_class - Type of drug
            drg_culpability - Level of culpability for crime
            drg_increasing_x, drg_reducing_x - A set of indicators that should increase or reduce the likelihood of being taken into custody. See variable labels for specific definitions.
            popwt - Population weight"#;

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

/// Load `ccdrug` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `ccdrug` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
