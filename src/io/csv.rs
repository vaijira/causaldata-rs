//! Reads an embedded CSV file into a Polars [`DataFrame`].

use std::io::Cursor;

use polars::prelude::*;

use crate::error::Result;

/// Parse `bytes` as a comma-separated file with a header row.
///
/// The schema is inferred from the whole file rather than a prefix, so columns
/// whose first rows happen to look integral are still typed correctly. Column
/// names are trimmed, mirroring `statsmodels`' `strip_column_names`, which the
/// Python package applies to every data set.
pub fn read_csv(bytes: &'static [u8]) -> Result<DataFrame> {
    let mut df = CsvReadOptions::default()
        .with_has_header(true)
        .with_infer_schema_length(None)
        .into_reader_with_file_handle(Cursor::new(bytes))
        .finish()?;
    strip_column_names(&mut df)?;
    Ok(df)
}

/// Trim leading and trailing whitespace from every column name, in place.
///
/// A blank header — `Mroz.csv` leads with the row numbers under one — becomes
/// `Unnamed: <index>`, which is what `pandas` calls it in the Python package.
pub fn strip_column_names(df: &mut DataFrame) -> Result<()> {
    let renames: Vec<(PlSmallStr, PlSmallStr)> = df
        .get_column_names()
        .iter()
        .enumerate()
        .filter_map(|(idx, name)| {
            let trimmed = name.trim();
            let target = if trimmed.is_empty() {
                format!("Unnamed: {idx}")
            } else if trimmed == name.as_str() {
                return None;
            } else {
                trimmed.to_owned()
            };
            Some((PlSmallStr::from(name.as_str()), PlSmallStr::from(target)))
        })
        .collect();
    for (from, to) in renames {
        df.rename(&from, to)?;
    }
    Ok(())
}
