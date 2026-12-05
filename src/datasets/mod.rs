//! One module per data set, each with its documentation and a `load`.
//!
//! | Data set | Description |
//! |---|---|
//! | [`abortion`] | Data on abortion legalization and sexually transmitted infections |
//! | [`adult_services`] | Data from a survey of internet-mediated sex workers |
//! | [`auto`] | Default Stata data set on automobiles |
//! | [`avocado`] | Data on avocado sales |
//! | [`black_politicians`] | The black_politicians data contains data from Broockman (2013) |
//! | [`castle`] | Data on castle-doctrine statutes and violent crime |
//! | [`ccdrug`] | Data on drug arrests in England and Wales from 2012 through 2015 |
//! | [`close_college`] | Data from Card (1995) to estimate the effect of college education on earnings |
//! | [`close_elections_lmb`] | A close-elections regression discontinuity study from Lee, Moretti, and Butler (2004) |
//! | [`cps_mixtape`] | Observational counterpart to experimental data from the National Supported Work Demonstration (NSW) job-training program in nsw_mixtape data |
//! | [`credit_cards`] | Data on castle-doctrine statutes and violent crime |
//! | [`gapminder`] | The gapminder data contains data on life expectancy and GDP per capita by country and year |
//! | [`google_stock`] | 84 days of Google and S&P 500 daily stock returns from 2015 |
//! | [`gov_transfers`] | Data from Manacorda, Miguel, and Vigorito (2011) |
//! | [`gov_transfers_density`] | Data from Manacorda, Miguel, and Vigorito (2011) |
//! | [`greek_data`] | Data from a fictional randomized heart transplant study |
//! | [`mortgages`] | Data from Fetter (2013) |
//! | [`mroz`] | Data from Mroz (1987) |
//! | [`nhefs`] | Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study |
//! | [`nhefs_codebook`] | Variable Documentation for National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study |
//! | [`nhefs_complete`] | Complete-case Data from National Health and Nutrition Examination Survey Data I Epidemiologic Follow-up Study |
//! | [`nsw_mixtape`] | Data from the National Supported Work Demonstration (NSW) job-training program |
//! | [`organ_donations`] | Data from Kessler and Roth (2014) |
//! | [`restaurant_inspections`] | Restaurant Inspection Data from Anchorage, Alaska |
//! | [`ri`] | A simple simulated data set for calculating p-values |
//! | [`scorecard`] | Data from the College Scorecard |
//! | [`snow`] | Data from John Snow's 1855 study of the cause of cholera |
//! | [`social_insure`] | Data from Cai, De Janvry, and Sadoulet (2015) on a social network experiment |
//! | [`texas`] | Data on prison capacity expansion in Texas |
//! | [`thornton_hiv`] | Data from an experiment about learning HIV test results |
//! | [`titanic`] | Data from the sinking of the Titanic |
//! | [`training_bias_reduction`] | Simulated data from a job training program |
//! | [`training_example`] | Simulated data from a job training program |
//! | [`yule`] | Data on poverty and poverty relief in England in the 19th century |

pub mod abortion;
pub mod adult_services;
pub mod auto;
pub mod avocado;
pub mod black_politicians;
pub mod castle;
pub mod ccdrug;
pub mod close_college;
pub mod close_elections_lmb;
pub mod cps_mixtape;
pub mod credit_cards;
pub mod gapminder;
pub mod google_stock;
pub mod gov_transfers;
pub mod gov_transfers_density;
pub mod greek_data;
pub mod mortgages;
pub mod mroz;
pub mod nhefs;
pub mod nhefs_codebook;
pub mod nhefs_complete;
pub mod nsw_mixtape;
pub mod organ_donations;
pub mod restaurant_inspections;
pub mod ri;
pub mod scorecard;
pub mod snow;
pub mod social_insure;
pub mod texas;
pub mod thornton_hiv;
pub mod titanic;
pub mod training_bias_reduction;
pub mod training_example;
pub mod yule;

use crate::Dataset;

/// Every data set in the collection, ordered by name.
pub static DATASETS: &[&Dataset] = &[
    &abortion::DATASET,
    &adult_services::DATASET,
    &auto::DATASET,
    &avocado::DATASET,
    &black_politicians::DATASET,
    &castle::DATASET,
    &ccdrug::DATASET,
    &close_college::DATASET,
    &close_elections_lmb::DATASET,
    &cps_mixtape::DATASET,
    &credit_cards::DATASET,
    &gapminder::DATASET,
    &google_stock::DATASET,
    &gov_transfers::DATASET,
    &gov_transfers_density::DATASET,
    &greek_data::DATASET,
    &mortgages::DATASET,
    &mroz::DATASET,
    &nhefs::DATASET,
    &nhefs_codebook::DATASET,
    &nhefs_complete::DATASET,
    &nsw_mixtape::DATASET,
    &organ_donations::DATASET,
    &restaurant_inspections::DATASET,
    &ri::DATASET,
    &scorecard::DATASET,
    &snow::DATASET,
    &social_insure::DATASET,
    &texas::DATASET,
    &thornton_hiv::DATASET,
    &titanic::DATASET,
    &training_bias_reduction::DATASET,
    &training_example::DATASET,
    &yule::DATASET,
];
