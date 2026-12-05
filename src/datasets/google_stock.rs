//! Data on Google and S&P 500 Daily Stock Returns
//!
//! The google_stock data contains data on daily stock returns for Google and
//! the S&P 500 for May through Augut 2015, centering around the August 10, 2015
//! announcement that Google would reorganize under parent company Alphabet.
//! This data was used in the Event Studies chapter in The Effect.
//!
//! # Source
//!
//! Matt Dancho and Davis Vaughan (2021). tidyquant: Tidy Quantitative Financial
//! Analysis. R package version 1.0.3.
//! <https://CRAN.R-project.org/package=tidyquant>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 84
//!     Number of variables - 6
//!     Variables name definitions::
//!             Date - The date
//!             Google_Return - Daily GOOG Stock Return (1 = 100 percent daily return)
//!             SP500_Return - Daily S&P 500 Index Return (1 = 100 percent daily return)
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/google_stock/google_stock_data.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "google_stock";
/// One-line title.
pub const TITLE: &str = r#"Data on Google and S&P 500 Daily Stock Returns"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"?"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Matt Dancho and Davis Vaughan (2021). tidyquant: Tidy Quantitative Financial Analysis. R package version 1.0.3. https://CRAN.R-project.org/package=tidyquant"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"84 days of Google and S&P 500 daily stock returns from 2015"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The google_stock data contains data on daily stock returns for Google and the S&P 500 for May through Augut 2015, centering around the August 10, 2015 announcement that Google would reorganize under parent company Alphabet. This data was used in the Event Studies chapter in The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 84
    Number of variables - 6
    Variables name definitions::
            Date - The date
            Google_Return - Daily GOOG Stock Return (1 = 100 percent daily return)
            SP500_Return - Daily S&P 500 Index Return (1 = 100 percent daily return)"#;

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

/// Load `google_stock` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `google_stock` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
