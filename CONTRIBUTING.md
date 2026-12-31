# Contributing

Thanks for your interest in Nuflow. The maintainer workflow is documented in
`SKILL.md` (architecture, invariants, handoff state) — read it before making
changes.

## Ground rules

- Open an issue or discussion before large changes; small fixes can go
  straight to a pull request.
- Never modify original EPUBs or overwrite existing outputs — this is a
  product invariant, as are the ZIP `mimetype`-first rule and preserving
  animated/multi-page/CMYK images unchanged.
- UI strings must be localized in all 44 languages (`src/i18n/<lang>.rs`
  plus helpers in `src/i18n/extra.rs`); regenerate the preview snapshot with
  `python3 scripts/generate-preview-locales.py`.
- Update `README.md`, `USER_GUIDE.md`, `CHANGELOG.md`, and `SKILL.md` in the
  same PR when behaviour, counts, or architecture change.
- No new dependencies without discussing first.

## Checks

```sh
cargo fmt --check
cargo check --locked --all-targets
cargo check --locked --no-default-features --lib --bins   # headless core + CLI
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo audit
bash scripts/check-version-sync.sh
python3 scripts/generate-preview-locales.py --check
```

Fuzz targets (nightly toolchain): see `fuzz/README.md`.
Benchmark: `bash scripts/bench-corpus.sh`.
