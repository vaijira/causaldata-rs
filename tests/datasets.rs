//! Checks every data set against the shape the Python package produces.
//!
//! The expected counts below were read off `causaldata` (Python) directly, so
//! a failure here means the Rust readers have drifted from the shared data
//! files rather than that the data changed.

use causaldata::datasets;
use polars::prelude::*;

/// `(name, rows, columns)` for all 34 data sets.
const EXPECTED: &[(&str, usize, usize)] = &[
    ("abortion", 19584, 22),
    ("adult_services", 1787, 31),
    ("auto", 74, 12),
    ("avocado", 169, 3),
    ("black_politicians", 5593, 14),
    ("castle", 550, 139),
    ("ccdrug", 16973, 45),
    ("close_college", 3010, 8),
    ("close_elections_lmb", 13588, 9),
    ("cps_mixtape", 15992, 11),
    ("credit_cards", 30000, 4),
    ("gapminder", 1704, 6),
    ("google_stock", 84, 3),
    ("gov_transfers", 1948, 5),
    ("gov_transfers_density", 52549, 1),
    ("greek_data", 20, 4),
    ("mortgages", 214144, 6),
    ("Mroz", 753, 9),
    ("nhefs", 1629, 67),
    ("nhefs_codebook", 64, 2),
    ("nhefs_complete", 1566, 67),
    ("nsw_mixtape", 445, 11),
    ("organ_donations", 162, 4),
    ("restaurant_inspections", 27178, 5),
    ("ri", 8, 5),
    ("scorecard", 48445, 7),
    ("snow", 4, 4),
    ("social_insure", 1410, 13),
    ("texas", 816, 12),
    ("thornton_hiv", 4820, 7),
    ("titanic", 2201, 4),
    ("training_bias_reduction", 8, 4),
    ("training_example", 25, 9),
    ("yule", 32, 5),
];

#[test]
fn every_dataset_loads_with_the_expected_shape() {
    for (name, rows, columns) in EXPECTED {
        let df = causaldata::load(name).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(df.shape(), (*rows, *columns), "{name} has the wrong shape");
    }
}

#[test]
fn the_registry_covers_every_dataset_exactly_once() {
    assert_eq!(causaldata::DATASETS.len(), EXPECTED.len());
    for (name, ..) in EXPECTED {
        let dataset = causaldata::dataset(name).unwrap_or_else(|| panic!("{name} missing"));
        assert_eq!(dataset.name, *name);
        assert!(!dataset.title.is_empty(), "{name} has no title");
        assert!(!dataset.note.is_empty(), "{name} has no variable notes");
    }
}

#[test]
fn lookup_is_case_insensitive_and_rejects_unknown_names() {
    assert!(causaldata::dataset("MROZ").is_some());
    assert!(causaldata::dataset("thornton_HIV").is_some());
    assert!(matches!(
        causaldata::load("not_a_dataset"),
        Err(causaldata::Error::UnknownDataset(name)) if name == "not_a_dataset"
    ));
}

#[test]
fn mroz_yes_no_columns_become_booleans() {
    let df = datasets::mroz::load().unwrap();
    for name in ["lfp", "wc", "hc"] {
        assert_eq!(df.column(name).unwrap().dtype(), &DataType::Boolean);
    }
    // 428 of the 753 women are in the labour force, as in the Python package.
    let in_labour_force = df
        .column("lfp")
        .unwrap()
        .as_materialized_series()
        .bool()
        .unwrap()
        .sum()
        .unwrap();
    assert_eq!(in_labour_force, 428);
    // The unnamed leading CSV column keeps the name pandas gives it.
    assert_eq!(df.get_column_names()[0].as_str(), "Unnamed: 0");
}

#[test]
fn organ_donations_gains_the_derived_quarter_index() {
    let df = datasets::organ_donations::load().unwrap();
    let quarters = df.column("Quarter").unwrap().str().unwrap();
    let numbers = df.column("Quarter_Num").unwrap().i64().unwrap();
    for (quarter, number) in quarters.iter().zip(numbers.iter()) {
        let expected = match quarter.unwrap() {
            "Q12011" => 2,
            "Q22011" => 3,
            "Q32011" => 4,
            "Q42011" => 5,
            "Q12012" => 6,
            _ => 1,
        };
        assert_eq!(number.unwrap(), expected);
    }
}

#[test]
fn stata_value_labels_become_strings() {
    let df = datasets::titanic::load().unwrap();
    let class = df.column("class").unwrap();
    assert_eq!(class.dtype(), &DataType::String);
    assert_eq!(class.str().unwrap().get(0), Some("1st class"));
    assert_eq!(
        df.column("survived").unwrap().str().unwrap().get(0),
        Some("yes")
    );
}

#[test]
fn stata_dates_become_date_columns() {
    let df = datasets::avocado::load().unwrap();
    let date = df.column("Date").unwrap();
    assert_eq!(date.dtype(), &DataType::Date);
    // 2015-12-27, the first row in the file.
    let days = date.cast(&DataType::Int32).unwrap();
    assert_eq!(days.i32().unwrap().get(0), Some(16_796));
}

#[test]
fn stata_missing_values_become_nulls() {
    let df = datasets::nhefs::load().unwrap();
    let nulls: usize = df.columns().iter().map(|c| c.null_count()).sum();
    assert_eq!(nulls, 6343);
}

#[cfg(feature = "ndarray")]
mod arrays {
    use super::*;
    use causaldata::NdarrayDataset;

    #[test]
    fn every_dataset_splits_into_arrays() {
        for dataset in causaldata::DATASETS {
            // Two data sets hold no numbers at all — `nhefs_codebook` is prose
            // and `titanic` is four columns of value labels — so there is
            // nothing to put in an `f64` array and they are expected to fail.
            let df = dataset.load().unwrap();
            let numeric = df
                .columns()
                .iter()
                .any(|c| c.dtype().is_primitive_numeric() || c.dtype() == &DataType::Boolean);
            if !numeric {
                assert!(dataset.load_ndarray().is_err(), "{}", dataset.name);
                continue;
            }
            let data = dataset
                .load_ndarray()
                .unwrap_or_else(|e| panic!("{}: {e}", dataset.name));
            assert_eq!(data.endog.len(), data.exog.nrows());
            assert_eq!(data.exog.ncols(), data.exog_names.len());
            assert!(!data.endog_name.is_empty());
        }
    }

    #[test]
    fn a_leading_string_column_is_skipped_not_used_as_the_outcome() {
        let data = datasets::greek_data::load_ndarray().unwrap();
        assert_eq!(data.endog_name, "l");
        assert_eq!(data.skipped, vec!["name".to_string()]);
        assert_eq!(data.exog.dim(), (20, 2));
    }

    #[test]
    fn an_explicit_outcome_column_must_be_numeric() {
        let df = datasets::greek_data::load().unwrap();
        assert!(matches!(
            NdarrayDataset::from_frame_with_endog(&df, 0),
            Err(causaldata::Error::NotNumeric { .. })
        ));
        assert!(matches!(
            NdarrayDataset::from_frame_with_endog(&df, 99),
            Err(causaldata::Error::ColumnIndex {
                index: 99,
                width: 4
            })
        ));
    }

    #[test]
    fn nulls_arrive_as_nan() {
        let data = datasets::nhefs::load_ndarray().unwrap();
        assert!(data.exog.iter().any(|v| v.is_nan()));
    }
}
