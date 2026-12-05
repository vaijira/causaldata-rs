//! Data from 'Black Politicians are More Intrinsically Motivated to Advance Blacks' Interests'
//!
//! The black_politicians data contains data from Broockman (2013) on a field
//! experiment where the author sent fictional emails purportedly sent by Black
//! people to legislators in the United States. The experiment sought to
//! determine whether the effect of the email being from "out-of-district"
//! (someone who can't vote for you and so provides no extrinsic motivation to
//! reply) would have a smaller effect on response rates for Black legislators
//! than for non-Black ones, providing evidence of additional intrinsic
//! motivation on the part of Black legislators to help Black people. This data
//! was used in the Matching chapter of The Effect.
//!
//! # Source
//!
//! Broockman, D.E., 2013. Black politicians are more intrinsically motivated to
//! advance blacks' interests: A field experiment manipulating political
//! incentives. American Journal of Political Science, 57(3), pp.521-536.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 5593
//!     Number of variables - 14
//!     Variables name definitions::
//!             leg_black - Legislator receiving email is Black
//!             treat_out - Email is from out-of-district
//!             responded - Legislator responded to email
//!             totalpop - District population
//!             medianhhincom - District median household income
//!             black_medianhh - District median household income among Black people
//!             white_medianhh - District median household income among White people
//!             blackpercent - Percentage of district that is Black
//!             statessquireindex - State's Squire index
//!             nonblacknonwhite - Legislator receiving email is neither Black nor White
//!             urbanpercent - Percentage of district that is urban
//!             leg_senator - Legislator receiving email is a senator
//!             leg_democrat - Legislator receiving email is in the Democratic party
//!             south - Legislator receiving email is in the Southern United States
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/black_politicians/black_politicians.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "black_politicians";
/// One-line title.
pub const TITLE: &str = r#"Data from 'Black Politicians are More Intrinsically Motivated to Advance Blacks' Interests'"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Broockman, D.E."#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Broockman, D.E., 2013. Black politicians are more intrinsically motivated to advance blacks' interests: A field experiment manipulating political incentives. American Journal of Political Science, 57(3), pp.521-536."#;
/// A one-sentence description.
pub const DESCRSHORT: &str = r#"The black_politicians data contains data from Broockman (2013)."#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The black_politicians data contains data from Broockman (2013) on a field experiment where the author sent fictional emails purportedly sent by Black people to legislators in the United States. The experiment sought to determine whether the effect of the email being from "out-of-district" (someone who can't vote for you and so provides no extrinsic motivation to reply) would have a smaller effect on response rates for Black legislators than for non-Black ones, providing evidence of additional intrinsic motivation on the part of Black legislators to help Black people. This data was used in the Matching chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 5593
    Number of variables - 14
    Variables name definitions::
            leg_black - Legislator receiving email is Black
            treat_out - Email is from out-of-district
            responded - Legislator responded to email
            totalpop - District population
            medianhhincom - District median household income
            black_medianhh - District median household income among Black people
            white_medianhh - District median household income among White people
            blackpercent - Percentage of district that is Black
            statessquireindex - State's Squire index
            nonblacknonwhite - Legislator receiving email is neither Black nor White
            urbanpercent - Percentage of district that is urban
            leg_senator - Legislator receiving email is a senator
            leg_democrat - Legislator receiving email is in the Democratic party
            south - Legislator receiving email is in the Southern United States"#;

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

/// Load `black_politicians` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `black_politicians` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
