# causaldata-rs (`causaldata`)

The Rust port of [`NickCH-K/causaldata`](https://github.com/NickCH-K/causaldata)
(the companion data packages for R, Stata and Python): the data sets used by the
code examples in [The Effect](https://theeffectbook.net),
[Causal Inference: The Mixtape](https://mixtape.scunning.com/index.html) and
[Causal Inference: What If?](https://www.hsph.harvard.edu/miguel-hernan/causal-inference-book/),
handed back as [Polars](https://pola.rs) `DataFrame`s.

All 34 data sets are bundled directly in the crate, with the same variable
documentation the other packages carry.

## Installation

```sh
cargo add causaldata
```

Or depend on this repository directly:

```toml
[dependencies]
causaldata = { git = "https://github.com/vaijira/causaldata-rs" }
```

## Usage

```rust
use causaldata::datasets::mroz;

let df = mroz::load()?;
assert_eq!(df.shape(), (753, 9));

println!("{}", mroz::DESCRLONG); // what the data is
println!("{}", mroz::NOTE);      // what each variable means
```

Or look a data set up by name at runtime:

```rust
let df = causaldata::load("thornton_hiv")?;

for dataset in causaldata::DATASETS {
    println!("{:>24}  {}", dataset.name, dataset.descr_short);
}
```

`cargo run --example list` prints the whole collection with its shapes.

### `ndarray` output

With the default `ndarray` feature, a data set also comes back split the way
the Python package splits it for `statsmodels` — an outcome vector and a design
matrix:

```rust
let data = causaldata::datasets::close_college::load_ndarray()?;
println!("{} ~ {:?}", data.endog_name, data.exog_names);
println!("{:?}", data.exog.dim());
```

The outcome is the first column, matching the Python package's `endog_idx=0`,
except where that column is a string identifier (`name`, `State`, `data_id`, …)
that cannot live in an `f64` array — then it is the first column that can, named
in `endog_name`, with the rest listed in `skipped`. `titanic` and
`nhefs_codebook` hold no numbers at all and return an error here.

Turn the feature off with `default-features = false` to drop the `ndarray`
dependency and keep only the Polars output.

## How data is synced from upstream

This repository is completely self-contained — no git submodules, no `build.rs`,
and no network access required to build or test the crate.

The exact upstream `NickCH-K/causaldata` commit is pinned in `upstream.toml`.
The `xtask/` workspace tool fetches that upstream revision, copies the raw
`.csv`/`.dta` files into `data/`, and regenerates `src/datasets/*.rs` and
`src/datasets/mod.rs` from the upstream Python `data.py` metadata:

```sh
# Check if NickCH-K/causaldata has new commits
cargo xtask check-upstream

# Sync to the latest upstream commit and update upstream.toml
cargo xtask sync --update

# Re-sync deterministically from the commit currently pinned in upstream.toml
cargo xtask sync

# Sync from a local checkout of causaldata (offline / fast iteration)
cargo xtask sync --local /path/to/causaldata

# Verify generated files and data/ match the pinned upstream source without modifying anything
cargo xtask sync --check
```

Hand-written code lives in `src/lib.rs`, `src/error.rs`, `src/io/`,
`src/ndarray.rs` and `src/transforms.rs` (the two data sets the Python package
post-processes: `Mroz`'s yes/no columns and `organ_donations`' derived quarter
index).

Ten of the data sets are CSV; the other 24 are Stata `.dta`, read by the
pure-Rust [`dta`](https://crates.io/crates/dta) crate. The conversions follow
`pandas.read_stata`: Stata missing values (`.`, `.a` … `.z`) become nulls,
value-labelled variables become strings holding the labels, and `%td`/`%tc`
variables become `Date`/`Datetime` columns. Integer columns containing missing
values stay integers here rather than being widened to floats as `pandas` does,
since Polars has nullable integers.

## Publishing

Because `data/` and `src/datasets/` are committed in the repository and listed
in `Cargo.toml`'s `include` (while `xtask/`, `.github/`, and `upstream.toml` are
excluded), packaging is straightforward:

```sh
cargo xtask verify   # fmt, clippy, tests (default + no-default-features)
cargo package        # ~2.6 MiB compressed, well under crates.io's 10 MiB limit
```

Pushing a version tag matching `Cargo.toml` (for example `git tag v0.1.7 && git push origin v0.1.7`) triggers `.github/workflows/release.yml`, which verifies the crate, publishes to `crates.io` using `CARGO_REGISTRY_TOKEN`, and creates a GitHub Release.

## Tests

```sh
cargo test
```

The suite checks every data set against the row and column counts the Python
package produces, plus the value-label, date, missing-value and ndarray
behaviour.

## License

MIT — see [LICENSE](LICENSE). Upstream data sets and documentation are
copyright Nick Huntington-Klein and their respective original authors.
