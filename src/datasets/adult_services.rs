//! Data from a survey of internet-mediated sex workers
//!
//! This data comes from a survey of 700 internet-mediated sex workers in 2008
//! and 2009, asking the same sex workers standard labor market information over
//! several time periods. This data is used in the Panel Data chapter of Causal
//! Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Cunningham, Scott, and Todd D. Kendall. 2011. “Prostitution 2.0: The
//! Changing Face of Sex Work.” Journal of Urban Economics 69: 273–87.
//!
//! Cunningham, Scott, and Todd D. Kendall. 2014. “Examining the Role of Client
//! Reviews and Reputation Within Online Prostitution.” In, edited by Scott
//! Cunningham and Manisha Shah. Vol. Handbook on the Economics of Prostitution.
//! Oxford University Press.
//!
//! Cunningham, Scott, and Todd D. Kendall. 2016. “Prostitution Labor Supply and
//! Education.” Review of Economics of the Household. Forthcoming.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 1787
//!     Number of variables - 31
//!     Variables name definitions::
//!             id - Provider identifier
//!             session - Client session identifier
//!             age - Age of provider
//!             age_cl - Age of Client
//!             appearance_cl - Client Attractiveness (Scale of 1 to 10)
//!             bmi - Body Mass Index
//!             schooling - Imputed Years of Schooling
//!             asq_cl - Age of Client Squared
//!             provider_second - Second Provider Involved
//!             asian_cl - Asian Client
//!             black_cl - Black Client
//!             hispanic_cl - Hispanic Client
//!             othrace_cl - Other Ethnicity Client
//!             reg - Client was a Regular
//!             hot - Met Client in Hotel
//!             massage_cl - Gave Client a Massage
//!             lnw - Log of Hourly Wage
//!             llength - Ln(Length)
//!             unsafe - Unprotected sex with client of any kind
//!             asian - race==1. Asian
//!             black - race==2. Black
//!             hispanic - race==3. Hispanic
//!             other - race==4. Other
//!             white - race==5. White
//!             asq - Age of provider squared
//!             cohab - ms==Cohabitating (living with a partner) but unmarried
//!             married - ms==Currently married and living with your spouse
//!             divorced - ms==Divorced and not remarried
//!             separated - ms==Married but not currently living with your spouse
//!             nevermarried - ms==Single and never married
//!             widowed - ms==Widowed and not remarried
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/adult_services/adult_services.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "adult_services";
/// One-line title.
pub const TITLE: &str = r#"Data from a survey of internet-mediated sex workers"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cunningham and Kendall"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cunningham, Scott, and Todd D. Kendall. 2011. “Prostitution 2.0: The Changing Face of Sex Work.” Journal of Urban Economics 69: 273–87.
Cunningham, Scott, and Todd D. Kendall. 2014. “Examining the Role of Client Reviews and Reputation Within Online Prostitution.” In, edited by Scott Cunningham and Manisha Shah. Vol. Handbook on the Economics of Prostitution. Oxford University Press.
Cunningham, Scott, and Todd D. Kendall. 2016. “Prostitution Labor Supply and Education.” Review of Economics of the Household. Forthcoming."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data from a survey of internet-mediated sex workers"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data comes from a survey of 700 internet-mediated sex workers in 2008 and 2009, asking the same sex workers standard labor market information over several time periods. This data is used in the Panel Data chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 1787
    Number of variables - 31
    Variables name definitions::
            id - Provider identifier
            session - Client session identifier
            age - Age of provider
            age_cl - Age of Client
            appearance_cl - Client Attractiveness (Scale of 1 to 10)
            bmi - Body Mass Index
            schooling - Imputed Years of Schooling
            asq_cl - Age of Client Squared
            provider_second - Second Provider Involved
            asian_cl - Asian Client
            black_cl - Black Client
            hispanic_cl - Hispanic Client
            othrace_cl - Other Ethnicity Client
            reg - Client was a Regular
            hot - Met Client in Hotel
            massage_cl - Gave Client a Massage
            lnw - Log of Hourly Wage
            llength - Ln(Length)
            unsafe - Unprotected sex with client of any kind
            asian - race==1. Asian
            black - race==2. Black
            hispanic - race==3. Hispanic
            other - race==4. Other
            white - race==5. White
            asq - Age of provider squared
            cohab - ms==Cohabitating (living with a partner) but unmarried
            married - ms==Currently married and living with your spouse
            divorced - ms==Divorced and not remarried
            separated - ms==Married but not currently living with your spouse
            nevermarried - ms==Single and never married
            widowed - ms==Widowed and not remarried"#;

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

/// Load `adult_services` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `adult_services` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
