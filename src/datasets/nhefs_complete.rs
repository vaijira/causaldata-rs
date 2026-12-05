//! Complete-case Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study
//!
//! nhefs_complete is the same as nhefs, but only participants with complete
//! data are included. The variables that need to be complete to be included
//! are: qsmp, sex, race, age, school, smokeintensity, smokeyrs, exercise,
//! active, wt71, wt82, wt82_71.
//!
//! # Source
//!
//! wwwn.cdc.gov/nchs/nhanes/nhefs/
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 1556
//!     Number of variables -67
//!     See the nhefs_codebook data set for variable documentation
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/nhefs_complete/nhefs_complete.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "nhefs_complete";
/// One-line title.
pub const TITLE: &str = r#"Complete-case Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"CDC"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"wwwn.cdc.gov/nchs/nhanes/nhefs/"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Complete-case Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"nhefs_complete is the same as nhefs, but only participants with complete data are included. The variables that need to be complete to be included are: qsmp, sex, race, age, school, smokeintensity, smokeyrs, exercise, active, wt71, wt82, wt82_71."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 1556
    Number of variables -67
    See the nhefs_codebook data set for variable documentation"#;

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

/// Load `nhefs_complete` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `nhefs_complete` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
