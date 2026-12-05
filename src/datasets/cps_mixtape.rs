//! Observational counterpart to nsw_mixtape data
//!
//! Data from the Current Population Survey on participation in the National
//! Supported Work Demonstration (NSW) job-training program experiment. This is
//! used as an observational comparison to the NSW experimental data from the
//! nsw_mixtape data. This data is used in the Matching and Subclassification
//! chapter of Causal Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Dejejia, Rajeev H., and Sadek Wahba. 1999. “Causal Effects in
//! Nonexperimental Studies: Reevaluating the Evaluation of Training Programs.”
//! Journal of the American Statistical Association 94 (448): 1053–62."
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 15992
//!     Number of variables - 711
//!     Variables name definitions::
//!             data_id - Individual ID
//!             treat - In the National Supported Work Demonstration Job Training Program
//!             age - Age in years
//!             educ - Years of education
//!             black - Race: Black
//!             hisp - Ethnicity: Hispanic
//!             marr - Married
//!             nodegree - Has no degree
//!             re74 - Real earnings 1974
//!             re75 - Real earnings 1975
//!             re78 - Real earnings 1978
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/cps_mixtape/cps_mixtape.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "cps_mixtape";
/// One-line title.
pub const TITLE: &str = r#"Observational counterpart to nsw_mixtape data"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Public domain"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Dejejia, Rajeev H., and Sadek Wahba. 1999. “Causal Effects in Nonexperimental Studies: Reevaluating the Evaluation of Training Programs.” Journal of the American Statistical Association 94 (448): 1053–62.""#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Observational counterpart to experimental data from the National Supported Work Demonstration (NSW) job-training program in nsw_mixtape data"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"Data from the Current Population Survey on participation in the National Supported Work Demonstration (NSW) job-training program experiment. This is used as an observational comparison to the NSW experimental data from the nsw_mixtape data. This data is used in the Matching and Subclassification chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 15992
    Number of variables - 711
    Variables name definitions::
            data_id - Individual ID
            treat - In the National Supported Work Demonstration Job Training Program
            age - Age in years
            educ - Years of education
            black - Race: Black
            hisp - Ethnicity: Hispanic
            marr - Married
            nodegree - Has no degree
            re74 - Real earnings 1974 
            re75 - Real earnings 1975
            re78 - Real earnings 1978"#;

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

/// Load `cps_mixtape` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `cps_mixtape` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
