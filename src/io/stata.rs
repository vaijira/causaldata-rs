//! Reads an embedded Stata `.dta` file into a Polars [`DataFrame`].
//!
//! Most of the data sets in this collection ship as `.dta` rather than CSV, so
//! this module is what gives the Rust crate the same coverage as the Python
//! package. Decoding is done by the pure-Rust [`dta`] crate; we walk the file
//! once and fill one column builder per variable.
//!
//! The conversions mirror what `pandas.read_stata` does by default:
//!
//! * Stata missing values (`.`, `.a` … `.z`) become nulls.
//! * Variables carrying a value-label set become strings holding the labels.
//! * `%td` / `%tc` formatted variables become `Date` / `Datetime` columns.

use std::io::Cursor;

use dta::stata::dta::dta_reader::DtaReader;
use dta::stata::dta::value::Value;
use dta::stata::dta::value_label_table::ValueLabelTable;
use dta::stata::dta::variable::Variable;
use dta::stata::dta::variable_type::VariableType;
use polars::prelude::*;

use crate::error::{Error, Result};

/// Days between Stata's epoch (1960-01-01) and the Unix epoch (1970-01-01).
const STATA_EPOCH_DAYS: i32 = 3653;
/// The same offset expressed in milliseconds, for `%tc` variables.
const STATA_EPOCH_MILLIS: i64 = STATA_EPOCH_DAYS as i64 * 86_400_000;

/// Parse `bytes` as a Stata data file of any release from 102 through 119.
pub fn read_dta(bytes: &'static [u8]) -> Result<DataFrame> {
    let characteristics = DtaReader::new()
        .from_reader(Cursor::new(bytes))
        .read_header()?
        .read_schema()?;
    let schema = characteristics.schema().clone();

    // Value labels live after the records in the file, but we need them while
    // building the columns, so read that section first and then seek back.
    let mut labels = ValueLabelTable::new();
    let mut label_reader = characteristics.seek_value_labels()?;
    label_reader.read_remaining_into(&mut labels)?;

    let variables = schema.variables();
    let mut builders: Vec<Builder> = variables.iter().map(Builder::for_variable).collect();

    let mut records = label_reader.seek_records()?;
    while let Some(record) = records.read_record()? {
        for ((builder, value), variable) in builders
            .iter_mut()
            .zip(record.values())
            .zip(variables.iter())
        {
            builder.push(value, variable, &labels)?;
        }
    }

    let height = builders.first().map_or(0, Builder::len);
    let columns = builders
        .into_iter()
        .zip(variables.iter())
        .map(|(builder, variable)| {
            let series = builder.finish(variable.name().trim());
            apply_display_format(series, variable.format()).map(Column::from)
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(DataFrame::new(height, columns)?)
}

/// One in-progress column, typed to match the Stata variable it came from.
enum Builder {
    I8(Vec<Option<i8>>),
    I16(Vec<Option<i16>>),
    I32(Vec<Option<i32>>),
    F32(Vec<Option<f32>>),
    F64(Vec<Option<f64>>),
    Str(Vec<Option<String>>),
    /// An integer variable with an attached value-label set, resolved to the
    /// label text as it is read.
    Labeled(Vec<Option<String>>),
}

impl Builder {
    fn for_variable(variable: &Variable) -> Self {
        if !variable.value_label_name().is_empty() {
            return Builder::Labeled(Vec::new());
        }
        match variable.variable_type() {
            VariableType::Byte => Builder::I8(Vec::new()),
            VariableType::Int => Builder::I16(Vec::new()),
            VariableType::Long => Builder::I32(Vec::new()),
            VariableType::Float => Builder::F32(Vec::new()),
            VariableType::Double => Builder::F64(Vec::new()),
            VariableType::FixedString(_) | VariableType::LongString => Builder::Str(Vec::new()),
        }
    }

    fn push(
        &mut self,
        value: &Value<'_>,
        variable: &Variable,
        labels: &ValueLabelTable,
    ) -> Result<()> {
        match self {
            Builder::I8(v) => v.push(as_i64(value).map(|n| n as i8)),
            Builder::I16(v) => v.push(as_i64(value).map(|n| n as i16)),
            Builder::I32(v) => v.push(as_i64(value).map(|n| n as i32)),
            Builder::F32(v) => v.push(as_f64(value).map(|n| n as f32)),
            Builder::F64(v) => v.push(as_f64(value)),
            Builder::Str(v) => v.push(as_string(value, variable)?),
            Builder::Labeled(v) => {
                let code = as_i64(value).map(|n| n as i32);
                // A code with no matching label keeps its numeric text rather
                // than silently turning into a null.
                v.push(code.map(|code| {
                    labels
                        .label_for(variable, code)
                        .map_or_else(|| code.to_string(), str::to_owned)
                }));
            }
        }
        Ok(())
    }

    fn len(&self) -> usize {
        match self {
            Builder::I8(v) => v.len(),
            Builder::I16(v) => v.len(),
            Builder::I32(v) => v.len(),
            Builder::F32(v) => v.len(),
            Builder::F64(v) => v.len(),
            Builder::Str(v) | Builder::Labeled(v) => v.len(),
        }
    }

    fn finish(self, name: &str) -> Series {
        let name = PlSmallStr::from(name);
        match self {
            Builder::I8(v) => Series::new(name, v),
            Builder::I16(v) => Series::new(name, v),
            Builder::I32(v) => Series::new(name, v),
            Builder::F32(v) => Series::new(name, v),
            Builder::F64(v) => Series::new(name, v),
            Builder::Str(v) | Builder::Labeled(v) => Series::new(name, v),
        }
    }
}

fn as_i64(value: &Value<'_>) -> Option<i64> {
    match value {
        Value::Byte(v) => v.present().map(i64::from),
        Value::Int(v) => v.present().map(i64::from),
        Value::Long(v) => v.present().map(i64::from),
        Value::Float(v) => v.present().map(|f| f as i64),
        Value::Double(v) => v.present().map(|f| f as i64),
        Value::String(s) => s.trim().parse::<i64>().ok(),
        Value::LongStringRef(_) => None,
    }
}

fn as_f64(value: &Value<'_>) -> Option<f64> {
    match value {
        Value::Byte(v) => v.present().map(f64::from),
        Value::Int(v) => v.present().map(f64::from),
        Value::Long(v) => v.present().map(f64::from),
        Value::Float(v) => v.present().map(f64::from),
        Value::Double(v) => v.present(),
        Value::String(s) => s.trim().parse::<f64>().ok(),
        Value::LongStringRef(_) => None,
    }
}

fn as_string(value: &Value<'_>, variable: &Variable) -> Result<Option<String>> {
    match value {
        Value::String(s) => Ok(Some(s.as_ref().to_owned())),
        Value::Byte(v) => Ok(v.present().map(|n| n.to_string())),
        Value::Int(v) => Ok(v.present().map(|n| n.to_string())),
        Value::Long(v) => Ok(v.present().map(|n| n.to_string())),
        Value::Float(v) => Ok(v.present().map(|n| n.to_string())),
        Value::Double(v) => Ok(v.present().map(|n| n.to_string())),
        // No data set in this collection uses strL storage; resolving one would
        // need a second pass over the file's long-string section.
        Value::LongStringRef(_) => Err(Error::Polars(PolarsError::ComputeError(
            format!(
                "Stata variable `{}` uses strL storage, which is not supported",
                variable.name()
            )
            .into(),
        ))),
    }
}

/// Turn Stata's temporal display formats into real Polars temporal columns.
///
/// Anything else is left as the numeric type it was stored as.
fn apply_display_format(series: Series, format: &str) -> Result<Series> {
    let code = format.trim_start_matches('%').trim_start_matches('-');
    if code.starts_with("td") || code.starts_with('d') {
        let days = series.cast(&DataType::Int32)?;
        let shifted = days.i32()?.apply_values(|d| d - STATA_EPOCH_DAYS);
        Ok(shifted.into_series().cast(&DataType::Date)?)
    } else if code.starts_with("tc") || code.starts_with("tC") {
        let millis = series.cast(&DataType::Int64)?;
        let shifted = millis.i64()?.apply_values(|ms| ms - STATA_EPOCH_MILLIS);
        Ok(shifted
            .into_series()
            .cast(&DataType::Datetime(TimeUnit::Milliseconds, None))?)
    } else {
        Ok(series)
    }
}
