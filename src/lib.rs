#![warn(missing_docs)]
//! Example data sets for causal inference textbooks, as Polars frames.
//!
//! This is the Rust port of the [`causaldata`](https://github.com/NickCH-K/causaldata)
//! packages for R, Python and Stata. It carries the same 34 data sets used by
//! *The Effect* (Huntington-Klein), *Causal Inference: The Mixtape*
//! (Cunningham) and *Causal Inference: What If* (Hernán and Robins), and hands
//! each one back as a [`polars::prelude::DataFrame`].
//!
//! The raw `.csv` and `.dta` files are synced from the upstream `causaldata`
//! repository into `data/` (pinned in `upstream.toml`) and embedded into the
//! crate at compile time with `include_bytes!`, leaving nothing to download or
//! find at runtime.
//!
//! # Loading a data set
//!
//! ```
//! use causaldata::datasets::mroz;
//!
//! let df = mroz::load()?;
//! assert_eq!(df.shape(), (753, 9));
//! # Ok::<(), causaldata::Error>(())
//! ```
//!
//! Every data set also carries the documentation from the other packages:
//!
//! ```
//! use causaldata::datasets::mroz;
//!
//! assert_eq!(mroz::TITLE, "U.S. Women's Labor-Force Participation");
//! println!("{}", mroz::NOTE); // variable definitions
//! ```
//!
//! # Looking a data set up by name
//!
//! ```
//! let df = causaldata::load("thornton_hiv")?;
//! assert_eq!(df.height(), 4820);
//!
//! for dataset in causaldata::DATASETS {
//!     println!("{:>24}  {}", dataset.name, dataset.descr_short);
//! }
//! # Ok::<(), causaldata::Error>(())
//! ```
//!
//! # `ndarray` output
//!
//! With the default `ndarray` feature, a data set can also come back split the
//! way `statsmodels` splits it in the Python package: an outcome vector and a
//! design matrix. See [`NdarrayDataset::from_frame`] for how the outcome
//! column is chosen.
//!
//! ```
//! # #[cfg(feature = "ndarray")] {
//! let data = causaldata::datasets::greek_data::load_ndarray()?;
//! assert_eq!(data.endog.len(), data.exog.nrows());
//! # }
//! # Ok::<(), causaldata::Error>(())
//! ```

pub mod datasets;
pub mod error;
pub mod io;
#[cfg(feature = "ndarray")]
pub mod ndarray;
mod transforms;

pub use datasets::DATASETS;
pub use error::{Error, Result};
#[cfg(feature = "ndarray")]
pub use ndarray::{NdarrayDataset, to_ndarray};

use polars::prelude::DataFrame;

/// One data set: its documentation, plus the ability to materialise it.
///
/// Instances are the `DATASET` constants in the [`datasets`] modules, all of
/// which are collected in [`DATASETS`].
pub struct Dataset {
    /// The name used by the R and Stata packages, e.g. `"thornton_hiv"`.
    pub name: &'static str,
    /// One-line title.
    pub title: &'static str,
    /// Whose data this is.
    pub copyright: &'static str,
    /// Papers and packages the data came from.
    pub source: &'static str,
    /// A one-sentence description.
    pub descr_short: &'static str,
    /// A paragraph on what the data contains and which chapter uses it.
    pub descr_long: &'static str,
    /// Row and column counts, and the definition of every variable.
    pub note: &'static str,
    /// Reads the embedded file. Use [`Dataset::load`] instead of calling this.
    pub(crate) loader: fn() -> Result<DataFrame>,
}

impl Dataset {
    /// Decode the embedded file into a [`DataFrame`].
    ///
    /// The frame is built fresh on every call, so the caller owns it outright.
    pub fn load(&self) -> Result<DataFrame> {
        (self.loader)()
    }

    /// Load the data set and split it into `endog`/`exog` arrays.
    ///
    /// The outcome is the first numeric column — column 0, matching the
    /// `endog_idx=0` the Python package passes to `statsmodels`, unless that
    /// column is a string identifier. See [`NdarrayDataset::from_frame`].
    #[cfg(feature = "ndarray")]
    pub fn load_ndarray(&self) -> Result<NdarrayDataset> {
        NdarrayDataset::from_frame(&self.load()?)
    }
}

impl std::fmt::Debug for Dataset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Dataset")
            .field("name", &self.name)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

/// Find a data set by name, case-insensitively.
///
/// ```
/// assert!(causaldata::dataset("Mroz").is_some());
/// assert!(causaldata::dataset("mroz").is_some());
/// assert!(causaldata::dataset("nope").is_none());
/// ```
pub fn dataset(name: &str) -> Option<&'static Dataset> {
    DATASETS
        .iter()
        .copied()
        .find(|dataset| dataset.name.eq_ignore_ascii_case(name))
}

/// Load a data set by name.
///
/// Returns [`Error::UnknownDataset`] if no data set goes by that name; see
/// [`DATASETS`] for the full list.
pub fn load(name: &str) -> Result<DataFrame> {
    dataset(name)
        .ok_or_else(|| Error::UnknownDataset(name.to_owned()))?
        .load()
}
