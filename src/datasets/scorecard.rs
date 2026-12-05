//! Data from the College Scorecard
//!
//! From the College Scorecard, this data set contains by-college-by-year data
//! on how students who attended those colleges are doing. This data is not just
//! limited to four-year colleges and includes a very wide variety of
//! institutions. Note that the labor market (earnings, working) and repayment
//! rate data do not refer to the same cohort of students, but rather are
//! matched on the year in which outcomes are recorded. Labor market data refers
//! to cohorts beginning college as undergraduates ten years prior, repayment
//! rate data refers to cohorts entering repayment seven years prior.
//! Institution names have been dropped from this file to save space, but are
//! available in the version of this data in the R package. This data is used in
//! the Describing Variables chapter in The Effect by Huntington-Klein.
//!
//! # Source
//!
//! Education Data Portal (Version 0.4.0 - Beta), Urban Institute, Center on
//! Education Data and Policy, accessed June 28, 2019.
//! <https://educationdata.urban.org/documentation/,> Scorecard.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 48445
//!     Number of variables - 8
//!     Variables name definitions::
//!             unitid - College identifiers
//!             inst_name - Name of the college or university
//!             state_abbr - Two-letter abbreviation for the state the college is in
//!             pred_degree_awarded_ipeds - Predominant degree awarded. 1 = less-than-two-year, 2 = two-year, 3 = four-year+}
//!             year - Year in which outcomes are measured
//!             earnings_med - Median earnings among students (a) who received federal financial aid, (b) who began as undergraduates at the institution ten years prior, (c) with positive yearly earnings
//!             count_not_working - Number of students who are (a) not working (not necessarily unemployed), (b) received federal financial aid, and (c) who began as undergraduates at the institution ten years prior
//!             count_working - Number of students who are (a) working, (b) who received federal financial aid, and (c) who began  as undergraduates at the institution ten years prior
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/scorecard/scorecard.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "scorecard";
/// One-line title.
pub const TITLE: &str = r#"Data from the College Scorecard"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"College Scorecard"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Education Data Portal (Version 0.4.0 - Beta), Urban Institute, Center on Education Data and Policy, accessed June 28, 2019. https://educationdata.urban.org/documentation/, Scorecard."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from the College Scorecard"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"From the College Scorecard, this data set contains by-college-by-year data on how students who attended those colleges are doing. This data is not just limited to four-year colleges and includes a very wide variety of institutions. Note that the labor market (earnings, working) and repayment rate data do not refer to the same cohort of students, but rather are matched on the year in which outcomes are recorded. Labor market data refers to cohorts beginning college as undergraduates ten years prior, repayment rate data refers to cohorts entering repayment seven years prior. Institution names have been dropped from this file to save space, but are available in the version of this data in the R package. This data is used in the Describing Variables chapter in The Effect by Huntington-Klein."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 48445
    Number of variables - 8
    Variables name definitions::
            unitid - College identifiers
            inst_name - Name of the college or university
            state_abbr - Two-letter abbreviation for the state the college is in
            pred_degree_awarded_ipeds - Predominant degree awarded. 1 = less-than-two-year, 2 = two-year, 3 = four-year+}
            year - Year in which outcomes are measured
            earnings_med - Median earnings among students (a) who received federal financial aid, (b) who began as undergraduates at the institution ten years prior, (c) with positive yearly earnings
            count_not_working - Number of students who are (a) not working (not necessarily unemployed), (b) received federal financial aid, and (c) who began as undergraduates at the institution ten years prior
            count_working - Number of students who are (a) working, (b) who received federal financial aid, and (c) who began  as undergraduates at the institution ten years prior"#;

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

/// Load `scorecard` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `scorecard` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
