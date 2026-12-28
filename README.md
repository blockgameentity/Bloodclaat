# Bloodclaat

Translates Rust crates into [Blood](https://github.com/anomalyco/blood), written in Blood.
The goal is whole codebases with all their external crates, as readable Blood with no Rust left behind an FFI.

## Status

One crate goes through completely: `victory-isa-ref` from Bloody (no dependencies, no `unsafe`), 199 of 199 items.
The result type-checks and gives Rust's answers on every opcode, apart from the sign and payload of NaNs.

Two real programs run as translated, with nothing edited by hand:

- A command-line archiver, 13,749 of 13,834 items with its external crates. 126 of 132 checks beside the Rust program gave the
  same; the other six are two runs with a file name that is not UTF-8, which stops the program. It takes about as long as the
  original, but up to three times the processor time.
- A command-line tool with an HTTP server of its own, 1,166 of 1,166 items without its external crates. All 173 calls that were
  compared gave the same. A panic while a request is served ends the whole program, where Rust ends only that connection.

So does a real library with an HTTP client, 2,869 of 2,978 items with its external crates and all 171 of its own. Small programs
that call it, built once with Rust and once translated, gave the same output, byte for byte, and the same 11 results against a
test server on the same machine; the requests differed only in the order and case of their headers.

The test build is the whole workspace of Bloody with what it reaches of its external crates: 183 crates with 157,520 items.
Measured at a9e376ea (2026-12-26):

| | Items without a reported gap | Left |
|---|---|---|
| Bloody's own 26 crates | 32,098 of 33,062 (97.1%) | 964 |
| 157 external crates | 121,417 of 124,458 (97.6%) | 3,041 |
| All | 153,515 of 157,520 (97.5%) | 4,005 |

The runtime stands in for 157 of those left.
A generic function copied for a type counts as an item for each copy.
Not in the count (46,532 at 6173624c): items that the program does not reach or that are generic and nothing uses (`--all`
translates the first too), and the mapped crates below.
Every function that C calls now runs its translated body; at 15cbee65, 1,433 of them only stopped the program.

A generic item counts as left when the program uses it and no copy of it was made. Versions before 15cbee65 passed
those over, so their figures are not to be compared directly with these.

It is an upper bound for what works: Bloody itself does not build yet once translated. The last `blood check` of all of it
(db4c38c2, 2026-12-25) refused 1,315 definitions (1,235 at 58ef6397, 1,827 at 4b899ef8), about a third of them in Bloody's own crates, and errors of one step can
hide those of the next. A crate counts as finished only when it also behaves as in Rust. Forty-two crates have no gap.

Like `std`, these crates are not translated but mapped onto Blood's parallel loops, channels, cells, locks, maps and runtime:
`rayon`, `rayon_core`, `crossbeam_channel`, `arc_swap`, `once_cell`'s `Lazy`, `lock_api`, `parking_lot`, `hashbrown`, `smallvec`, `sharded_slab`,
`thread_local`, `dashmap`, `anyhow`, `zerocopy`, `bitvec`, `ahash`, `bytemuck`, `slotmap`, `ringbuf`, `itoa`, `zmij`,
`cpp_demangle`, `cpufeatures` (no feature of the processor is answered), `getrandom` (the kernel's, nothing else), the text of `uuid`'s `Uuid` (mapped onto the runtime), commands and pipelines of `redis`, `generic_array`, `hybrid_array` and `typenum` (so far only `GenericArray` and the numbers asked of a type), and `rkyv` with its helper crates. Of `tokio` and `futures`, `block_on`, `#[tokio::main]`,
`tokio::spawn`, its handles, `sleep`, `mpsc`, `oneshot`, `broadcast`, `watch`, `Mutex`, `RwLock`, `timeout` of a receive or a handle, `interval`, `Semaphore`, `Notify`, the runtime `Builder` and `block_on`, `signal` and `ctrl_c`, `select!` of receives, handles, sleeps and ticks are mapped so far, as is the client of `reqwest` over libcurl, and of `sqlx` the PostgreSQL pool, its queries and transactions, over libpq. Of `axum`, a `Router` whose handlers take a `Path`, a `String` body or an extractor of the program (which may read a `Json` or a `Query`) is served by a server of our own; there a panic in a request ends the whole program, unlike in Rust.

The largest gaps: generic functions copied for a type Blood has no name for, temporaries and calls that may drop a value with drop
work, raw addresses, and writes through a `&mut` that a struct holds.
Anything unsupported is listed with its file and line, and that function's body becomes a stub that panics.

## Use

Needs Blood, clang and lld (`nix develop` gives the last two, jq, and libcurl, which translated `reqwest` programs link, with zlib, brotli or zstd beside it where they decode these; translated `sqlx` programs link libpq 17 or later), jq 1.8 or later, perl, and a nightly Rust toolchain on `PATH`.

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

## What comes out

A package laid out as the Rust project is, for someone to go on with by hand:

- the program's own modules at the top, `net.blood` for `net.rs`, with the author's names, comments and order
- `net.derived.blood` beside it: what serde, clap and other derives wrote. `Debug` stays a `@derive`
- `crates/NAME/`: the other crates of the workspace; `extern-crates/NAME/`: the libraries, only what the program reaches
- `rt/`: the part of our runtime that the program uses

Chains of iterators are often written out as loops still, and a fallback after a call as a `match`. Names of the runtime are
long, and a comment that stands first in a branch may be lost.

## Blood versions

Bloodclaat is written for Blood 0.0.23, and so are the packages it writes: each is pinned with
`toolchain` in its `package.blood`. Blood promises nothing between versions: 0.0.23 refuses a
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
