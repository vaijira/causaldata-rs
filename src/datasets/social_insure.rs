//! Data from Cai, De Janvry, and Sadoulet (2015)
//!
//! The social_insure data contains data from Jai, De Janvry, and Saoudlet
//! (2015) on a two-round social network-based experiment on getting farmers to
//! get insurance. See the paper for more details. This data is used in the
//! Instrumental Variables chapter of The Effect.
//!
//! # Source
//!
//! Cai, J., De Janvry, A. and Sadoulet, E., 2015. Social networks and the
//! decision to insure. American Economic Journal: Applied Economics, 7(2),
//! pp.81-108.
//!
//! # Variables
//!
//! ```text
//! ::
//!     Number of observations - 1410
//!     Number of variables - 13
//!     Variables name definitions::
//!             address - Natural village
//!             village - Administrative village
//!             takeup_survey - Whether farmer ended up purchasing insurance. (1 = yes)
//!             age - Household Characteristics - Age
//!             agpop - Household Characteristics - Household Size
//!             ricearea_2010 - Area of Rice Production
//!             disaster_prob - Perceived Probability of Disasters Next Year
//!             male - Household Caracteristics: Gender of Household Head (1 = male)
//!             default - "Default option" in experimental format assigned to. (1 = default is to buy, 0 = default is to not buy)
//!             intensive - Whether or not was assigned to "intensive" experimental session (1 = yes)
//!             risk_averse - Risk aversion measurement
//!             literacy - 1 = literate, 0 = illiterate
//!             pre_takeup_rate - Takeup rate prior to experiment
//! ```

use polars::prelude::DataFrame;

use crate::Dataset;
use crate::error::Result;
#[cfg(feature = "ndarray")]
use crate::ndarray::NdarrayDataset;

/// The file synced from the upstream Python package, embedded at compile time.
const DATA: &[u8] = include_bytes!("../../data/social_insure/Cai_2015.csv");

/// The name this data set goes by in every `causaldata` package.
pub const NAME: &str = "social_insure";
/// One-line title.
pub const TITLE: &str = r#"Data from Cai, De Janvry, and Sadoulet (2015)"#;
/// Whose data this is.
pub const COPYRIGHT: &str = r#"Cai, J., De Janvry, A. and Sadoulet, E., 2015."#;
/// Papers and packages the data came from.
pub const SOURCE: &str = r#"Cai, J., De Janvry, A. and Sadoulet, E., 2015. Social networks and the decision to insure. American Economic Journal: Applied Economics, 7(2), pp.81-108."#;
/// A one-sentence description.
pub const DESCRSHORT: &str =
    r#"Data from Cai, De Janvry, and Sadoulet (2015) on a social network experiment"#;
/// A paragraph on what the data contains and which chapter uses it.
pub const DESCRLONG: &str = r#"The social_insure data contains data from Jai, De Janvry, and Saoudlet (2015) on a two-round social network-based experiment on getting farmers to get insurance. See the paper for more details. This data is used in the Instrumental Variables chapter of The Effect."#;
/// Row and column counts, and the definition of every variable.
pub const NOTE: &str = r#"::
    Number of observations - 1410
    Number of variables - 13
    Variables name definitions::
            address - Natural village
            village - Administrative village
            takeup_survey - Whether farmer ended up purchasing insurance. (1 = yes)
            age - Household Characteristics - Age
            agpop - Household Characteristics - Household Size
            ricearea_2010 - Area of Rice Production
            disaster_prob - Perceived Probability of Disasters Next Year
            male - Household Caracteristics: Gender of Household Head (1 = male)
            default - "Default option" in experimental format assigned to. (1 = default is to buy, 0 = default is to not buy)
            intensive - Whether or not was assigned to "intensive" experimental session (1 = yes)
            risk_averse - Risk aversion measurement
            literacy - 1 = literate, 0 = illiterate
            pre_takeup_rate - Takeup rate prior to experiment"#;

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

/// Load `social_insure` as a [`DataFrame`].
pub fn load() -> Result<DataFrame> {
    crate::io::csv::read_csv(DATA)
}

/// Load `social_insure` split into an outcome vector and a design matrix.
///
/// See [`crate::ndarray::NdarrayDataset`].
#[cfg(feature = "ndarray")]
pub fn load_ndarray() -> Result<NdarrayDataset> {
    NdarrayDataset::from_frame(&load()?)
}
