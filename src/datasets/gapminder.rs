//! Data from gapminder
//!
//! This data set is the same one found in the gapminder package in R as of
//! 2020. This data set is used in the Fixed Effects chapter of The Effect.
//!
//! # Source
//!
//! <http://www.gapminder.org/data/>
//!
//! Jennifer Bryan (2017). gapminder: Data from Gapminder. R package version
//! 0.3.0. <https://CRAN.R-project.org/package=gapminder>
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 1704
//!     Number of variables - 6
//!     Variables name definitions::
//!             country - The country
//!             continent - The continent the country is in
//!             year - The year data was collected. Ranges from 1952 to 2007 in increments of 5 years
//!             lifeExp - Life expectancy at birth, in years
//!             pop - Population
//!             gdpPercap - GDP per capita (US$, inflation-adjusted)
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/gapminder/gapminder.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "gapminder";
/// One-line title.
pub const TITLE: &str = r#"Data from gapminder"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Gapminder"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"http://www.gapminder.org/data/
Jennifer Bryan (2017). gapminder: Data from Gapminder. R package version 0.3.0. https://CRAN.R-project.org/package=gapminder"#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"The gapminder data contains data on life expectancy and GDP per capita by country and year."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data set is the same one found in the gapminder package in R as of 2020. This data set is used in the Fixed Effects chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 1704
    Number of variables - 6
    Variables name definitions::
            country - The country
            continent - The continent the country is in
            year - The year data was collected. Ranges from 1952 to 2007 in increments of 5 years
            lifeExp - Life expectancy at birth, in years
            pop - Population
            gdpPercap - GDP per capita (US$, inflation-adjusted)"#;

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

/// Load `gapminder` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `gapminder` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
