# Bloodclaat

Translates Rust crates into [Blood](https://github.com/anomalyco/blood), written in Blood.
The goal is whole codebases with all their external crates, as readable Blood with no Rust left behind an FFI.

## Status

One crate goes through completely: `victory-isa-ref` from Bloody (no dependencies, no `unsafe`), 199 of 199 items.
The result type-checks and gives Rust's answers on every opcode, apart from the sign and payload of NaNs.

The test build is the whole workspace of Bloody with what it reaches of its external crates: 186 crates with 153,536 items.
Measured at bb03ca60 (2026-12-25):

| | Items without a reported gap | Left |
|---|---|---|
| Bloody's own 25 crates | 31,212 of 32,477 (96.1%) | 1,265 |
| 161 external crates | 117,794 of 121,059 (97.3%) | 3,265 |
| All | 149,006 of 153,536 (97.0%) | 4,530 |

A generic function copied for a type counts as an item for each copy.
Not in the count: 40,160 items that the program does not reach (`--all` translates them too, except
generic ones that nothing uses, which are listed beside the count), 7,443 generic
items that nothing uses, and the mapped crates below.

These figures are not to be compared directly with earlier ones. Since 0e3d55fc they are measured on release
builds (no `debug_assertions`, no overflow checks), and the total is smaller than at 6ccef1be (156,188): constants of
functions that nothing reaches left it, and are not yet counted as not reached. Thirteen calls of copies of
functions of dependencies (`serde_json`, `toml`, `toml_writer`, `rustix`), reading the program's configuration among
them, have been gaps since c033b748 and are being repaired.

It is an upper bound for what works. `blood check` of the whole program has not completed yet, so there is no
count of type errors beside these figures. A crate counts as finished only when it also behaves as in Rust.
Thirty-six crates have no gap; eight of those hold no code.

Like `std`, these crates are not translated but mapped onto Blood's parallel loops, channels, cells, locks, maps and runtime:
`rayon`, `rayon_core`, `crossbeam_channel`, `arc_swap`, `once_cell`'s `Lazy`, `lock_api`, `parking_lot`, `hashbrown`, `smallvec`, `sharded_slab`,
`thread_local`, `dashmap`, `anyhow`, `zerocopy`, `bitvec`, `ahash`, `bytemuck`, `slotmap`, `ringbuf`,
`cpp_demangle`, `cpufeatures` (no feature of the processor is answered), `getrandom` (the kernel's, nothing else), the text of `uuid`'s `Uuid` (mapped onto the runtime), `generic_array`, `hybrid_array` and `typenum` (so far only `GenericArray` and the numbers asked of a type), and `rkyv` with its helper crates. Of `tokio` and `futures`, `block_on`, `#[tokio::main]`,
`tokio::spawn`, its handles, `sleep`, `mpsc`, `oneshot`, `broadcast`, `watch`, `Mutex`, `RwLock`, `timeout` of a receive or a handle, `interval`, `Semaphore`, `Notify`, the runtime `Builder` and `block_on`, `signal` and `ctrl_c`, `select!` of receives, handles, sleeps and ticks are mapped so far, as is the client of `reqwest` over libcurl, and of `sqlx` the PostgreSQL pool, its queries and transactions, over libpq. Of `axum`, a `Router` whose handlers take a `Path` or a `String` body is served by a server of our own; there a panic in a request ends the whole program, unlike in Rust.

The largest gaps: generic functions copied for a type Blood has no name for, temporaries and calls that may drop a value with drop
work, raw addresses, and writes through a `&mut` that a struct holds.
Anything unsupported is listed with its file and line, and that function's body becomes a stub that panics.

## Use

Needs Blood, clang and lld (`nix develop` gives the last two, and libcurl, which translated `reqwest` programs link; translated `sqlx` programs link libpq 17 or later), and a nightly Rust toolchain on `PATH`.

    tools/translate MANIFEST_DIR OUT_DIR      # a crate and what it reaches of its dependencies -> one Blood package
    tools/closure DUMPS TARGET OUT PATTERN    # the same from dumps tools/rustc-dump already made
    tests/isa_ref/compare PATH_TO_CRATE       # run victory-isa-ref in Rust and Blood, compare
    blood test                                # the translator's own tests
    tests/run [PATTERN]                       # small Rust cases, run in both languages and compared
    tools/whole DUMPS TARGET OUT [PATTERN]     # a whole dumped build as one package, with a summary per crate
    tools/unpack DUMPS                        # unpack the dumps once for all later runs, instead of each for itself
    tools/newstubs BEFORE AFTER               # what became a panic stub or an own-code gap between two tools/whole runs

Of a dependency only what the program reaches is translated; `--all`, given last to `tools/translate` or
`tools/whole`, translates the whole of every crate; a generic item that Blood cannot say as it stands and that nothing in the
program uses is in no total, and is named on a line of its own, as such items of the program itself always are.
`--force`: see Blood versions below.

The dumps rely on unstable compiler output (`-Zunpretty=thir-flat`, rustdoc JSON), so a different nightly may
need changes in `thir/`. Last used with 1.102.0-nightly (2026-12-13).

## Blood versions

Bloodclaat is written for Blood 0.0.22, and so are the packages it writes: each is pinned with
`toolchain` in its `package.blood`. Blood promises nothing between versions: 0.0.22 refuses a
package pinned to 0.0.19; `BLOOD_TOOLCHAIN=0.0.19` runs it all the same.

    bloodclaat migrate DIR [--to X.Y.Z] [--check]     # any Blood package, translated or not

moves a package to a later Blood: it renames what was renamed, moves the pin, and lists with file
and line what it leaves to you. `--check` only says. It works on tokens, so strings and comments
stay. It writes all files or none, and not over changes git has not committed (`--force` does).

Each translated package also holds `bloodclaat.json`: what made it, from what, and a hash of each
generated file. Translating again into the same folder leaves files with the same text alone; if
someone has changed one, it names them and writes nothing unless `--force` is given. A package nobody
changed is better translated again by a newer Bloodclaat than migrated. `bloodclaat` here is the
translator: `blood build -o bloodclaat`.

## Layout

- `thir/`: reads rustc's typed, macro-expanded function bodies
- `krate.blood`, `krate_read.blood`, `krate_types.blood`: read rustdoc JSON (items, docs, visibility)
- `crates.blood`: several crates into one package, and which item a path names
- `emit/`: writes Blood
- `runtime/`: helpers joined into the `rt` namespace of every translated package
- `migrate/`: the manifest, writing over an earlier translation, and `bloodclaat migrate`
- `tools/rustc-dump`, `tools/census`: dump every crate of a cargo build, and count which constructs it uses
- `tools/coverage`: translate every dumped crate, run `blood check` on each and group its errors by kind
- `tools/next-blood`: what breaks with another Blood version
- `runs.blood`: what a run keeps for the next one, its times, and the layout of generated code
- `tests/cases/`: one small Rust crate per feature; `tests/all` runs every check, `tests/sizes` the rule that a file has 400 to 600 lines
- `tests/migrations/`: small Blood packages before and after `migrate` (`tests/migrate`)
- `docs/design.md`: how each Rust feature maps to Blood

## License

GPL-3.0, see `LICENSE`. Code translated from another project keeps that project's license.
