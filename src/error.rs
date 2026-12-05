//! Error type shared by every loader in this crate.

use std::fmt;

use polars::prelude::PolarsError;

/// Result alias used throughout the crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Anything that can go wrong while materialising a data set.
#[derive(Debug)]
pub enum Error {
    /// The Polars layer rejected the frame we built (or failed to parse a CSV).
    Polars(PolarsError),
    /// The embedded Stata file could not be decoded.
    Stata(dta::stata::dta::dta_error::DtaError),
    /// [`crate::load`] was called with a name that is not in [`crate::DATASETS`].
    UnknownDataset(String),
    /// A column could not be represented as `f64` for the ndarray output.
    NotNumeric {
        /// Name of the offending column.
        column: String,
        /// The Polars dtype that column actually has.
        dtype: String,
    },
    /// An ndarray conversion was asked for a column index that does not exist.
    ColumnIndex {
        /// The requested index.
        index: usize,
        /// How many columns the frame actually has.
        width: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Polars(e) => write!(f, "polars error: {e}"),
            Error::Stata(e) => write!(f, "could not read embedded Stata file: {e}"),
            Error::UnknownDataset(name) => write!(f, "unknown data set: {name}"),
            Error::NotNumeric { column, dtype } => write!(
                f,
                "column `{column}` has dtype {dtype}, which cannot be converted to f64"
            ),
            Error::ColumnIndex { index, width } => {
                write!(
                    f,
                    "column index {index} is out of range (frame has {width})"
                )
            }
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Polars(e) => Some(e),
            Error::Stata(e) => Some(e),
            _ => None,
        }
    }
}

impl From<PolarsError> for Error {
    fn from(e: PolarsError) -> Self {
        Error::Polars(e)
    }
}

impl From<dta::stata::dta::dta_error::DtaError> for Error {
    fn from(e: dta::stata::dta::dta_error::DtaError) -> Self {
        Error::Stata(e)
    }
}
