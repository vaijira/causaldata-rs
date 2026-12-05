//! Print every data set's name, shape and first few columns.
//!
//! ```text
//! cargo run --example list
//! ```

fn main() -> Result<(), causaldata::Error> {
    for dataset in causaldata::DATASETS {
        let df = dataset.load()?;
        let columns: Vec<String> = df
            .columns()
            .iter()
            .take(4)
            .map(|c| format!("{}: {}", c.name(), c.dtype()))
            .collect();
        println!(
            "{:>24}  {:>6} x {:>3}  {}",
            dataset.name,
            df.height(),
            df.width(),
            columns.join(", ")
        );
    }
    Ok(())
}
