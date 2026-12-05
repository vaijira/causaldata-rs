//! Data on avocado sales
//!
//! This data set includes information on the average price and total amount of
//! avocados sold across 169 weeks from 2015 to 2018. This data covers only
//! sales of 'conventional' avocados that take place in California. This data
//! was used in the Identification chapter of The Effect by Huntington-Klein
//!
//! # Source
//!
//! Kiggins, Justin. 2018. <https://www.kaggle.com/neuromusic/avocado-prices/>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 169
//!     Number of variables - 3
//!     Variables name definitions::
//!             Date - Date of observation
//!             AveragePrice - Average avocado price
//!             TotalVolume - Total volume of avocados sold
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/avocado/avocado.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "avocado";
/// One-line title.
pub const TITLE: &str = r#"Data on avocado sales"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Hass avocado board"#;
/// Papers and packages the data came from.
pub const SOURCE: &str =
    r#"Kiggins, Justin. 2018. https://www.kaggle.com/neuromusic/avocado-prices/"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on avocado sales"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data set includes information on the average price and total amount of avocados sold across 169 weeks from 2015 to 2018. This data covers only sales of 'conventional' avocados that take place in California. This data was used in the Identification chapter of The Effect by Huntington-Klein"#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 169
    Number of variables - 3
    Variables name definitions::
            Date - Date of observation
            AveragePrice - Average avocado price
            TotalVolume - Total volume of avocados sold"#;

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

/// Load `avocado` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `avocado` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
