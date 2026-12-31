# Security Policy

## Supported versions

Only the latest published release receives security fixes. The current
development version is listed in `Cargo.toml`; the latest release is on the
[Releases page](https://github.com/RustedNewfie/Nuflow/releases).

## Reporting a vulnerability

Please report suspected vulnerabilities privately by email to
[RustedNewfie@iCloud.com](mailto:RustedNewfie@iCloud.com) instead of opening
a public issue. Include:

- the Nuflow version and platform (macOS / Windows / Linux),
- a minimal EPUB (or generator) that reproduces the problem, if safe to share,
- what happens vs. what you expected (crash, hang, excessive memory/disk,
  output corruption, path escape, …).

Nuflow processes untrusted EPUB files, so parser robustness (ZIP/XML/CSS/HTML
and image headers) is in scope. Fuzz targets live in `fuzz/`; crash inputs
found there are welcome reports.

## Release integrity

Release assets ship with per-file `.sha256` files and a unified
`SHA256SUMS.txt`. macOS builds are ad-hoc signed and not notarized; the
Homebrew cask removes the quarantine attribute after install (disclosed in
`README.md`), so integrity rests on the pinned SHA-256 over HTTPS. Verify
checksums before running a downloaded build.
