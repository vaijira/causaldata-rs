//! Restaurant Inspection Data from Anchorage, Alaska
//!
//! The restaurant_inspections data contains data on restaurant health
//! inspections performed in Anchorage, Alaska. This data set is used in the
//! Regression chapter of The Effect.
//!
//! # Source
//!
//! Camus, Louis-Ashley. 2020.
//! <https://www.kaggle.com/loulouashley/inspection-score-restaurant-inspection>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 27178
//!     Number of variables - 5
//!     Variables name definitions::
//!             business_name - Name of restaurant/chain
//!             inspection_score - Health Inspection Score
//!             Year - Year of inspection
//!             NumberofLocations - Number of locations in restaurant chain
//!             Weekend - Was the inspection performed on a weekend?
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/restaurant_inspections/restaurant_data.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "restaurant_inspections";
/// One-line title.
pub const TITLE: &str = r#"Restaurant Inspection Data from Anchorage, Alaska"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"?"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Camus, Louis-Ashley. 2020. https://www.kaggle.com/loulouashley/inspection-score-restaurant-inspection"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Restaurant Inspection Data from Anchorage, Alaska"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The restaurant_inspections data contains data on restaurant health inspections performed in Anchorage, Alaska. This data set is used in the Regression chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 27178
    Number of variables - 5
    Variables name definitions::
            business_name - Name of restaurant/chain
            inspection_score - Health Inspection Score
            Year - Year of inspection
            NumberofLocations - Number of locations in restaurant chain
            Weekend - Was the inspection performed on a weekend?"#;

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

/// Load `restaurant_inspections` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `restaurant_inspections` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
