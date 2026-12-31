# Fuzzing (NF2-04)

Five cargo-fuzz targets cover the hand-rolled parser surface:
`zip_entries` (pipeline entry), `opf_validate` (container/OPF/validator),
`html_cleanup`, `css_cleanup`, `imaging_detect` (trait detection + bounded
decode). The fuzz crate builds the library with `default-features = false`,
so no GUI stack is compiled.

Seed corpora live in `fuzz/corpus/<target>/` (checked in). Crash inputs found
by scheduled runs belong in `fuzz/regression/<target>-<hash>` with a matching
regression test in `tests/` before the fix lands.

Run locally (nightly toolchain required by cargo-fuzz):

```sh
cargo install cargo-fuzz
cargo +nightly fuzz run zip_entries -- -max_total_time=60
cargo +nightly fuzz run opf_validate -- -max_total_time=60
cargo +nightly fuzz run html_cleanup -- -max_total_time=60
cargo +nightly fuzz run css_cleanup -- -max_total_time=60
cargo +nightly fuzz run imaging_detect -- -max_total_time=60
```

CI: `.github/workflows/fuzz.yml` runs each target time-boxed on a weekly
schedule and on manual dispatch, uploading crash artifacts on failure.
