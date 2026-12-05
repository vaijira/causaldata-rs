//! Data on Taiwanese Credit Card Holders
//!
//! Data from the UCI Machine Learning Repository on Taiwanese credit card
//! holders, the amount of their credit card bill, and whether their payment was
//! late. This data is used in the Matching chapter of The Effect by
//! Huntington-Klein.
//!
//! # Source
//!
//! Lichman, Moshe. 2013. UCI Machine Learning Repository.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 30000
//!     Number of variables - 4
//!     Variables name definitions::
//!             LateSept - Credit card payment is late in Sept 2005
//!             LateApril - Credit card payment is late in April 2005
//!             BillApril - Total bill in April 2005 in thousands of New Taiwan Dollars
//!             AGE - Age of card-holder
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/credit_cards/credit_cards.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "credit_cards";
/// One-line title.
pub const TITLE: &str = r#"Data on Taiwanese Credit Card Holders"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"UCI Machine Learning Repository"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Lichman, Moshe. 2013. UCI Machine Learning Repository."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on castle-doctrine statutes and violent crime"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"Data from the UCI Machine Learning Repository on Taiwanese credit card holders, the amount of their credit card bill, and whether their payment was late. This data is used in the Matching chapter of The Effect by Huntington-Klein."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 30000
    Number of variables - 4
    Variables name definitions::
            LateSept - Credit card payment is late in Sept 2005
            LateApril - Credit card payment is late in April 2005
            BillApril - Total bill in April 2005 in thousands of New Taiwan Dollars
            AGE - Age of card-holder"#;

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

/// Load `credit_cards` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `credit_cards` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
