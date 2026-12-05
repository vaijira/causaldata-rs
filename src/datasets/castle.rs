//! Data on castle-doctrine statutes and violent crime
//!
//! This data looks at the impact of castle-doctrine statutes on violent crime.
//! Data from the FBI Uniform Crime Reports Summary files are combined with
//! information on castle-doctrine/stand-your-ground law impementation in
//! different states. This data is used in the Difference-in-Differences chapter
//! of Causal Inference: The Mixtape by Cunningham.
//!
//! # Source
//!
//! Cheng, Cheng, and Mark Hoekstra. 2013. “Does Strengthening Self-Defense Law
//! Deter Crime or Escalate Violence? Evidence from Expansions to Castle
//! Doctrine.” Journal of Human Resources 48 (3): 821–54.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 550
//!     Number of variables - 139
//!     Variables name definitions::
//!             year - Year
//!             post - Post-treatment indicator
//!             sid - state id
//!             robbery_gun_r - Region-quarter fixed effects
//!             jhcitizen_c - justifiable homicide by private citizen count
//!             jhpolice_c - justifiable homicide by police count
//!             homicide - homicide count per 100,000 state population
//!             robbery - Region-quarter fixed effects
//!             assault - aggravated assault count per 100,000 state population
//!             burglary - burglary count per 100,000 state population
//!             larceny - larceny count per 100,000 state population
//!             motor - motor vehicle theft count per 100,000 state population
//!             murder - murder count per 100,000 state population
//!             unemployrt - unemployment rate
//!             blackm_15_24 - % of black male aged 15-24
//!             whitem_15_24 - % of white male aged 15-24
//!             blackm_25_44 - % of black male aged 25-44
//!             whitem_25_44 - % of white male aged 25-44
//!             poverty - poverty rate
//!             r20001 through r20104 - Region-quarter fixed effects
//!             trend_1 through trend_51 - State linear time trends
//!             l_homicide - Logged crime rate
//!             l_larceny - Logged crime rate
//!             l_motor - Logged crime rate
//!             l_police - Logged police presence
//!             l_income - Logged income
//!             l_prisoner - Logged number of prisoners
//!             l_lagprisoner - Lagged log prisoners
//!             l_exp_subsidy - Logged subsidy spending
//!             l_exp_pubwelfare - Logged public welfare spending
//!             lead1 through lead9 and lag0 through lag5 - Indicators of how many time periods until/since treatment
//!             popwt - Population weight
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/castle/castle.dta");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "castle";
/// One-line title.
pub const TITLE: &str = r#"Data on castle-doctrine statutes and violent crime"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Federal Bureau of Investigation"#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cheng, Cheng, and Mark Hoekstra. 2013. “Does Strengthening Self-Defense Law Deter Crime or Escalate Violence? Evidence from Expansions to Castle Doctrine.” Journal of Human Resources 48 (3): 821–54."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"Data on castle-doctrine statutes and violent crime"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"This data looks at the impact of castle-doctrine statutes on violent crime. Data from the FBI Uniform Crime Reports Summary files are combined with information on castle-doctrine/stand-your-ground law impementation in different states. This data is used in the Difference-in-Differences chapter of Causal Inference: The Mixtape by Cunningham."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 550
    Number of variables - 139
    Variables name definitions::
            year - Year
            post - Post-treatment indicator
            sid - state id
            robbery_gun_r - Region-quarter fixed effects
            jhcitizen_c - justifiable homicide by private citizen count
            jhpolice_c - justifiable homicide by police count
            homicide - homicide count per 100,000 state population
            robbery - Region-quarter fixed effects
            assault - aggravated assault count per 100,000 state population
            burglary - burglary count per 100,000 state population
            larceny - larceny count per 100,000 state population
            motor - motor vehicle theft count per 100,000 state population
            murder - murder count per 100,000 state population
            unemployrt - unemployment rate
            blackm_15_24 - % of black male aged 15-24
            whitem_15_24 - % of white male aged 15-24
            blackm_25_44 - % of black male aged 25-44
            whitem_25_44 - % of white male aged 25-44
            poverty - poverty rate
            r20001 through r20104 - Region-quarter fixed effects
            trend_1 through trend_51 - State linear time trends
            l_homicide - Logged crime rate
            l_larceny - Logged crime rate
            l_motor - Logged crime rate
            l_police - Logged police presence
            l_income - Logged income
            l_prisoner - Logged number of prisoners
            l_lagprisoner - Lagged log prisoners
            l_exp_subsidy - Logged subsidy spending
            l_exp_pubwelfare - Logged public welfare spending
            lead1 through lead9 and lag0 through lag5 - Indicators of how many time periods until/since treatment
            popwt - Population weight"#;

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

/// Load `castle` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::stata::read_dta(DATA)
}

/// Load `castle` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
