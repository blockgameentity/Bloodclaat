# Bloodclaat

Translates Rust crates into [Blood](https://github.com/anomalyco/blood), written in Blood.
The goal is whole codebases with all their external crates, as readable Blood with no Rust left behind an FFI.

## Status

One crate goes through completely: `victory-isa-ref` from Bloody (no dependencies, no `unsafe`), 199 of 199 items.
The result type-checks and gives Rust's answers on every opcode, apart from the sign and payload of NaNs.

The test build is Bloody with all its external crates: 212 crates, 223,792 items. Measured at 71a69ea (2026-12-23):

| | Items without a reported gap |
|---|---|
| Bloody's own 19 crates | 16,941 of 27,069 (62.6%) |
| 193 external crates | 132,014 of 196,723 (67.1%) |
| All | 148,955 of 223,792 (66.6%) |

That is an upper bound for what works: the package as a whole does not load in `blood check` yet (689 errors), and
a crate counts as finished only when it also behaves as in Rust. Twelve crates have no gap; seven of those hold no code.

The largest gaps: generic methods in traits and const generics, shared values that change (`Rc<RefCell<_>>`, `Arc<Mutex<_>>`),
stored capturing closures, drop order in temporaries, C strings, and `async`.
Anything unsupported is listed with its file and line, and that function's body becomes a stub that panics.

## Use

Needs Blood, clang and lld (`nix develop` gives the last two), and a nightly Rust toolchain on `PATH`.

    tools/translate MANIFEST_DIR OUT_DIR      # a crate and its dependencies -> one Blood package
    tools/closure DUMPS TARGET OUT PATTERN    # the same from dumps tools/rustc-dump already made
    tests/isa_ref/compare PATH_TO_CRATE       # run victory-isa-ref in Rust and Blood, compare
    blood test                                # the translator's own tests
    tests/run [PATTERN]                       # small Rust cases, run in both languages and compared
    tools/whole DUMPS TARGET OUT [PATTERN]     # a whole dumped build as one package, with a summary per crate

The dumps rely on unstable compiler output (`-Zunpretty=thir-flat`, rustdoc JSON), so a different nightly may
need changes in `thir/`. Last used with 1.102.0-nightly (2026-12-13) and Blood 0.0.19.

## Layout

- `thir/`: reads rustc's typed, macro-expanded function bodies
- `krate.blood`: reads rustdoc JSON (items, docs, visibility)
- `crates.blood`, `names.blood`: several crates into one package, and which item a path names
- `emit/`: writes Blood
- `runtime/`: helpers joined into the `rt` namespace of every translated package
- `tools/rustc-dump`, `tools/census`: dump every crate of a cargo build, and count which constructs it uses
- `tools/coverage`: translate every dumped crate, run `blood check` on each and group its errors by kind
- `tests/cases/`: one small Rust crate per feature; `tests/all` runs every check
- `docs/design.md`: how each Rust feature maps to Blood

## License

GPL-3.0, see `LICENSE`. Code translated from another project keeps that project's license.
