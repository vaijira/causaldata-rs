//! Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study
//!
//! nhefs is a cleaned data set of the data used in Causal Inference by Hernán
//! and Robins. nhefs is dataset containing data from the National Health and
//! Nutrition Examination Survey Data I Epidemiologic Follow-up Study (NHEFS).
//! The NHEFS was jointly initiated by the National Center for Health Statistics
//! and the National Institute on Aging in collaboration with other agencies of
//! the United States Public Health Service. A detailed description of the
//! NHEFS, together with publicly available data sets and documentation, can be
//! found at wwwn.cdc.gov/nchs/nhanes/nhefs/.
//!
//! # Source
//!
//! wwwn.cdc.gov/nchs/nhanes/nhefs/
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 1629
//!     Number of variables -67
//!     See the nhefs_codebook data set for variable documentation
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/nhefs/nhefs.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "nhefs";
/// One-line title.
pub const TITLE: &str = r#"Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"CDC"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"wwwn.cdc.gov/nchs/nhanes/nhefs/"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"nhefs is a cleaned data set of the data used in Causal Inference by Hernán and Robins. nhefs is dataset containing data from the National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study (NHEFS). The NHEFS was jointly initiated by the National Center for Health Statistics and the National Institute on Aging in collaboration with other agencies of the United States Public Health Service. A detailed description of the NHEFS, together with publicly available data sets and documentation, can be found at wwwn.cdc.gov/nchs/nhanes/nhefs/."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 1629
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

/// Load `nhefs` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `nhefs` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
