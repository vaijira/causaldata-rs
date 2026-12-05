//! Data on Automobiles from Stata
//!
//! his data, which comes standard in Stata, originally came from the April 1979
//! issue of Consumer Reports and from the United States Government EPA
//! statistics on fuel consumption; they were compiled and published by Chambers
//! et al. (1983). This data is used in the Probability and Regression Review
//! chapter of Causal Inference: The Mixtape.
//!
//! # Source
//!
//! Chambers, J. M., W. S. Cleveland, B. Kleiner, and P. A. Tukey. 1983.
//! Graphical Methods for Data Analysis. Belmont, CA: Wadsworth.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 74
//!     Number of variables - 12
//!     Variables name definitions::
//!             make - Make and Model
//!             price - Price
//!             mpg - Mileage (mpg)
//!             rep78 - Repair Record 1978
//!             headroom - Headroom (in.)
//!             trunk - Trunk space (cu. ft.)
//!             weight - Weight (lbs.)
//!             length - Length (in.)
//!             turn - Turn Circle (ft.)
//!             displacement - Displacement (cu. in.)
//!             gear_ratio - Gear Ratio
//!             foreign - Car type; 0 = Domestic, 1 = Foreign
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/auto/auto.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "auto";
/// One-line title.
pub const TITLE: &str = r#"Data on Automobiles from Stata"#;
/// Whose data this is.
pub const COPYRIGHT: &str =
    r#"Chambers, J. M., W. S. Cleveland, B. Kleiner, and P. A. Tukey. 1983"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Chambers, J. M., W. S. Cleveland, B. Kleiner, and P. A. Tukey. 1983. Graphical Methods for Data Analysis. Belmont, CA: Wadsworth."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Default Stata data set on automobiles."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"his data, which comes standard in Stata, originally came from the April 1979 issue of Consumer Reports and from the United States Government EPA statistics on fuel consumption; they were compiled and published by Chambers et al. (1983). This data is used in the Probability and Regression Review chapter of Causal Inference: The Mixtape."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 74
    Number of variables - 12
    Variables name definitions::
            make - Make and Model
            price - Price
            mpg - Mileage (mpg)
            rep78 - Repair Record 1978
            headroom - Headroom (in.)
            trunk - Trunk space (cu. ft.)
            weight - Weight (lbs.)
            length - Length (in.)
            turn - Turn Circle (ft.)
            displacement - Displacement (cu. in.)
            gear_ratio - Gear Ratio
            foreign - Car type; 0 = Domestic, 1 = Foreign"#;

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

/// Load `auto` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `auto` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
