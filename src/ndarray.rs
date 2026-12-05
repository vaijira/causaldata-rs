//! `ndarray` views of a data set, mirroring `statsmodels`' `Dataset`.
//!
//! The Python package hands every data set to `statsmodels` with
//! `endog_idx=0`, which splits the frame into an outcome vector (`endog`, the
//! first column) and a design matrix (`exog`, everything else). This module
//! does the same thing on top of Polars, so a frame can be handed straight to
//! a linear-algebra crate.
//!
//! Requires the `ndarray` feature, which is on by default.

// `::ndarray` disambiguates the crate from this module, which shares its name.
use ::ndarray::{Array1, Array2};
use polars::prelude::*;

use crate::error::{Error, Result};

/// A data set split into an outcome vector and a design matrix.
///
/// Nulls become `f64::NAN` — Polars has no null in an `f64` array, and NaN is
/// what `pandas`/`numpy` produce for the same data.
#[derive(Debug, Clone, PartialEq)]
pub struct NdarrayDataset {
    /// The outcome column.
    pub endog: Array1<f64>,
    /// The remaining columns, one row per observation.
    pub exog: Array2<f64>,
    /// Name of the column in [`Self::endog`].
    pub endog_name: String,
    /// Names of the columns in [`Self::exog`], in order.
    pub exog_names: Vec<String>,
    /// Columns left out because they are not numeric (strings, dates, value
    /// labels). They are reported rather than dropped silently.
    pub skipped: Vec<String>,
}

impl NdarrayDataset {
    /// Split `df` using its first numeric column as the outcome.
    ///
    /// The Python package always takes column 0, and so does this whenever
    /// that column is numeric. Around half of these data sets open with a
    /// string identifier (`name`, `State`, `data_id`, …) that has no place in
    /// an `f64` array, so the first column that does is used instead — and
    /// named in [`Self::endog_name`], with the rest listed in
    /// [`Self::skipped`]. Use [`Self::from_frame_with_endog`] to insist on a
    /// particular column.
    ///
    /// A frame with no numeric column at all — `nhefs_codebook` is two columns
    /// of prose — has nothing to put in an `f64` array, and returns
    /// [`Error::NotNumeric`].
    pub fn from_frame(df: &DataFrame) -> Result<Self> {
        let endog_idx = df
            .columns()
            .iter()
            .position(|column| is_numeric(column.dtype()))
            .unwrap_or(0);
        Self::from_frame_with_endog(df, endog_idx)
    }

    /// Split `df` using the column at `endog_idx` as the outcome.
    ///
    /// Returns [`Error::NotNumeric`] if that column is not numeric, and
    /// [`Error::ColumnIndex`] if it is out of range. Non-numeric columns
    /// elsewhere in the frame are skipped and listed in [`Self::skipped`].
    pub fn from_frame_with_endog(df: &DataFrame, endog_idx: usize) -> Result<Self> {
        let columns = df.columns();
        let width = columns.len();
        let endog_col = columns.get(endog_idx).ok_or(Error::ColumnIndex {
            index: endog_idx,
            width,
        })?;

        let endog = Array1::from(to_f64(endog_col)?);
        let endog_name = endog_col.name().to_string();

        let mut exog_names = Vec::new();
        let mut skipped = Vec::new();
        let mut exog_values: Vec<Vec<f64>> = Vec::new();
        for (idx, column) in columns.iter().enumerate() {
            if idx == endog_idx {
                continue;
            }
            match to_f64(column) {
                Ok(values) => {
                    exog_names.push(column.name().to_string());
                    exog_values.push(values);
                }
                Err(Error::NotNumeric { column, .. }) => skipped.push(column),
                Err(other) => return Err(other),
            }
        }

        let rows = df.height();
        let mut exog = Array2::<f64>::zeros((rows, exog_values.len()));
        for (col_idx, values) in exog_values.iter().enumerate() {
            for (row_idx, value) in values.iter().enumerate() {
                exog[[row_idx, col_idx]] = *value;
            }
        }

        Ok(NdarrayDataset {
            endog,
            exog,
            endog_name,
            exog_names,
            skipped,
        })
    }
}

/// Every numeric column of `df` as one matrix, in column order.
///
/// Non-numeric columns are an error here rather than a silent omission; use
/// [`NdarrayDataset`] if you want the tolerant behaviour.
pub fn to_ndarray(df: &DataFrame) -> Result<Array2<f64>> {
    let rows = df.height();
    let columns = df.columns();
    let mut out = Array2::<f64>::zeros((rows, columns.len()));
    for (col_idx, column) in columns.iter().enumerate() {
        for (row_idx, value) in to_f64(column)?.into_iter().enumerate() {
            out[[row_idx, col_idx]] = value;
        }
    }
    Ok(out)
}

/// Whether a column can be represented as `f64`.
fn is_numeric(dtype: &DataType) -> bool {
    dtype.is_primitive_numeric() || matches!(dtype, DataType::Boolean)
}

/// Cast one column to `f64`, turning nulls into NaN.
fn to_f64(column: &Column) -> Result<Vec<f64>> {
    let dtype = column.dtype();
    if !is_numeric(dtype) {
        return Err(Error::NotNumeric {
            column: column.name().to_string(),
            dtype: dtype.to_string(),
        });
    }
    let cast = column.cast(&DataType::Float64)?;
    let values = cast.f64()?;
    Ok(values.iter().map(|v| v.unwrap_or(f64::NAN)).collect())
}
