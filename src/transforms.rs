//! Per-data-set fix-ups applied after the file is parsed.
//!
//! Two data sets are not served raw by the Python package; these functions
//! reproduce what its `_get_data` does so the frames match across languages.

use polars::prelude::*;

use crate::error::Result;

/// `Mroz`: the three yes/no columns are read back as booleans.
pub fn mroz(mut df: DataFrame) -> Result<DataFrame> {
    for name in ["lfp", "wc", "hc"] {
        let flags = df
            .column(name)?
            .str()?
            .equal("yes")
            .into_series()
            .with_name(PlSmallStr::from(name))
            .into_column();
        df.with_column(flags)?;
    }
    Ok(df)
}

/// `organ_donations`: add the integer quarter index the Python package derives
/// from the `Quarter` labels.
pub fn organ_donations(mut df: DataFrame) -> Result<DataFrame> {
    let numbers: Int64Chunked = df
        .column("Quarter")?
        .str()?
        .iter()
        .map(|quarter| {
            Some(match quarter {
                Some("Q12011") => 2,
                Some("Q22011") => 3,
                Some("Q32011") => 4,
                Some("Q42011") => 5,
                Some("Q12012") => 6,
                _ => 1,
            })
        })
        .collect_ca(PlSmallStr::from_static("Quarter_Num"));
    df.with_column(numbers.into_series().into_column())?;
    Ok(df)
}
