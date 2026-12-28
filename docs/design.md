# Design

Input: rustc's typed bodies (`-Zunpretty=thir-flat`) and rustdoc JSON (items). Output: one Blood package.
Two types that two blocks of one function declare under one name are told apart only by rustc's verbose dump, taken where the plain one shows it (`tools/names-apart`): the later ones are named `Name__1`. A type is told apart on every line, also beside a `DefId(..)`, as that of a projection.

## Rules

1. **Never guess.** Code whose meaning cannot be kept goes through `Cx.problem`, which reports file and line and
   turns the function into a stub that panics. A gap is fine; a silent wrong answer is a bug.
2. **Same answers as an optimised Rust build**: integers wrap, casts saturate or truncate as Rust's do,
   out-of-range indexing stops the program, evaluation order and drop order are kept.
3. **Fix the construct, not the crate.** No crate, type or function of the translated code is named in the translator.
   Rust's own `core`, `alloc` and `std` are the exception: calls into them are mapped by table.
   So are the mapped crates, which Blood replaces with its own facilities: the one table of them is
   `mapped_crate` (`emit/mapped.blood`). None of their items are read, translated or counted, so what reaches
   them ends there. Their `use`s alone are read: rustc may print a type of `std` by the path a mapped crate
   re-exports it at, as `ringbuf::Arc`, and that name stands for the type.
   A mapped crate may name what the real one calls in a crate it depends on, as `sqlx` turns a column into a
   `Uuid`: those names stand in that table beside `mapped_crate` and nowhere else, such a constructor is reached
   as a root is, and where it is missing the call that needs it is a gap.
4. **Readable output.** Names, docs, comments and module structure survive. Prefer a Blood idiom or `std` call;
   put a helper in `runtime/` only when Blood has none.
5. **Every feature has a case** in `tests/cases` that prints values which would differ if the translation were wrong.

A function of the runtime for a value of a type is declared as that type's method, by Rust's own name: `pub fn Command.args(mut c: Command,
all: [str])`, a constructor as `Command.new`. In `emit/` it goes by one word, the type in small letters in front: `c.rt(w, "command_args")`,
called with the value first, marked `mut` or `move` as any argument. The last step (`by_method` in `migrate/written.blood`) writes `cmd.args(..)`
of that, by the runtime's declaration alone, so nothing in `emit/` spells a method of the runtime. It stays a call by its path,
`rt.Command.args(..)`, where the value is no place and no chain of calls on one line. A type joins by its name in `OWNERS`; the functions of one
that has not go by the one word until then. What stands for a `str`, a list or a number is a plain function: Blood has the methods of those.

## Mapping

| Rust | Blood |
|---|---|
| workspace with its dependencies | one package, one top-level namespace per crate; a second version of a crate gets a suffix |
| module, struct, enum, `impl` method | namespace, struct, enum, `Type.method` |
| a `HashMap` or `HashSet` keyed by an array (`[u8; 32]`) | keyed by the `Vec` of its values, since Blood hashes no array: the key of `insert`, `get`, `get_mut`, `contains`, `contains_key`, `remove` and `entry` is made into one. A key read back by iteration is that list, which is indexed and compared as the array is; where the array itself is wanted, and in `collect` and `from`, Blood rejects the translation. A gap: an array inside a struct or tuple key |
| `match map.entry(k)` and `if let` of it, `Entry::or_insert*`/`and_modify` (`emit/entries.blood`) | the key is named first and the map asked for it: `Occupied(o)` is the element as `get_mut` opens it, `Vacant(v)`'s `insert` inserts and looks the element up again; a `BTreeMap` element is taken out and put back, so this costs up to three lookups where Rust has one: a million `*m.entry(k).or_insert(0) += 1` over 1000 keys take 0.12 s on a `BTreeMap` where Rust takes 0.016 s (a `HashMap`, whose `or_insert` is one lookup, takes no longer than Rust's). `if let V(p) = m.entry(k).or_insert(v)` of either map is the entry's statements and then `if let Some(V(p)) = m.get_mut(&k)`, so what is written through `p` stays in the map. Gaps: an entry kept in a local or passed on, `remove_entry`, `remove` of one whose element is also used, `or_insert(v)` after `and_modify` where `v` runs something |
| a struct or enum named `Vec`, `Option`, `Result`, `Box`, `Map` or `Set` | named with `_own`, as it would hide Blood's type of that name; `Debug` shows Rust's name. A library's public type is named so too, and Blood code that uses it writes `Map_own` |
| two methods of one name on a type | one keeps `Type.name`: a trait of the program's goes by `Type.Trait_name`, others are numbered, `name_2`; a copy for const generics is named as its original |
| a constant as a length or a const argument in a declaration, `Chunks<u8, BLOCK_LEN>` | its number: that of the constant the module declares, or has by a `use`, by name or by glob; where neither is found, of the only one of that name. A gap: several of the name, reached another way |
| an `impl` for `&'static T` of a struct of the program, where `T` has none of that trait | the `impl` for `T`; `let a = *x.f()` of such a reference, out of what a call lends, is a value of its own |
| `usize`, `isize`, `char` | `u64`, `i64`, `u32`. Generic code that formats a parameter is copied where it is given a `char`; an impl that cannot be copied (formatting, `Drop` or a trait of the program on a generic type) given one is a gap. So is a `char` or a shared value given to a default method of a trait that formats its own type parameter, and a generic call that passes a type whose impl of a bounding trait is the second of two for one Blood type (`u32` beside `char`) and does something else, where Blood would run the first. A generic method of such a second impl is a function of its own, and a function that calls it on a parameter is copied once per type as Rust names it (`Path` beside `str`), so each reaches its own impl (`World.told_blocks`) (impls that differ in the trait's arguments alone are told apart, and those of `usize` and `u64`, or `isize` and `i64`, that differ in nothing but those names do the same, as do gimli's `ReaderOffset` for `u64` and `usize`, whose bodies answer the same for every value of 64 bits) (`emit/copy_names.blood`) |
| `String`, `&str`, `OsStr`, `OsString`, `Path` | `str`, which holds UTF-8 only. Where OS bytes that are not come in (`OsStrExt::from_bytes`, `OsStringExt::from_vec`, `env::var`, the arguments and the environment, `read_dir`, `read_link`, `canonicalize`), the program stops with a message and nothing is replaced: Rust goes on there. `as_bytes` and `into_vec` give the same bytes back. Anything else that could make such text is a gap |
| `str` and `String` methods | `runtime/str.blood`; an iterator such as `split` is the list of its pieces, made at once; parse and UTF-8 errors print as Rust's |
| a `&str` local that is only narrowed (`rest = &rest[n..]`) | a `view str`, narrowed as Rust does (`emit/foreign.blood`): Blood answers `len` and `s[a..b]` of a text in O(1), while a tail cloned each turn costs the square of the length (0.87 s for 128 KB by one character; 1 MB as a view, 0.05 s). Where what is left is kept, answered, stored, captured or walked by an iterator, and where the text it was cut from is assigned, it stays the copy. The bytes of it, `as_bytes()`, are a view too where they are only read by position (`iter`, `get`, `[i]`, `len`). Not yet: a text as the stream of a parser (winnow), a field, bytes handed to a function, and `String::pop`, `truncate` and `split_off`, which copy what is kept: Blood has no way to shorten a text in place (asked of it) |
| `slice::Iter`, `vec::IntoIter`, also counted by `enumerate` | `rt.Cursor<T>`, a list and a position; items that can change while shared are a gap. Ending one ends the items nobody took (`World.cursor_dispose`): what `next` handed out is a copy the cursor keeps, not an owner; a `&T` of the type such a cursor in a struct is of, where a method of the struct answers one, is the value (`hold_by_value`): Blood cannot lend the copy. A struct of the program whose own methods take its parameter as such a walk holds the cursor, and so do the impls and functions over it (`World.over_a_cursor`) |
| `v[k] = x` where `index_mut` goes through a trait method the type of `k` chooses, to an `entry(..).or_insert(constant)` of a map of the program, as `serde_json` does (`emit/setters.blood`) | a copy of that method that takes `x` and puts it there, `insert(k, x)` for the entry, so an existing key keeps its place and a value of the wrong kind panics with Rust's text. `x` is worked out first. `v[a][b] = x` takes `v[a]` out by such a copy, a constant left in its place, writes into it and sets it back: nothing is copied. A list's element, `get_mut(i).unwrap_or_else(|| panic!(..))`, is set the same way. Gaps ("index by"): a method that answers a place any other way, keys between that run something, `v[k] += x`, `v[k].as_array_mut()` and any other use of the `&mut` |
| `BTreeMap::range`, `BTreeSet::range` | `range_cloned`, a copy of the window. `.next()` right on it is where `for_each_range` stops, O(log n); `.next_back()` is searched for with such walks, O(log n) for each bit of the key, for unsigned integers and pairs of them. Other keys, and an end taken through an adapter (`.rev().take_while(..)`), copy the window. The bounds are written at the call or are a value: any of std's ranges, or a pair of `Bound` (`rt.ordered_bounds` panics where Rust does) |
| a `BTreeMap` or `BTreeSet` whose keys are arrays, or tuples holding them | Blood orders no array and takes no `impl` of its own for one: the collection is `rt.Tree` or `rt.TreeSet` (`runtime/ordered.blood`), which wraps each key and orders it by the runtime's `Order`, element by element as Rust does, for numbers, text, `Option`, pairs, triples and the array lengths listed there. Gaps: other lengths and part types, `retain`, indexing, `Debug`, a walk that lends the values, set operations |
| a type of the program that derives its order over an array | Blood's derived order goes through a field that is an array of numbers; over one inside another type, or of another element, the `impl std.Ord` is written out, comparing element by element where the runtime's `Order` has no `impl` |
| a local iterator stepped with `next` | a list and a position (`cursor`). Closures of `map`, `filter`, `filter_map`, `map_while`, `inspect` run at each `next`, over a list of what stands before the first of them. A stage after that which counts or remembers between items (`enumerate`, `take`, `skip_while`, ..) is a gap. `peek` takes a step and goes back, where the closures change nothing and run none of the program's code. Where they also cannot panic, a chain with a stage a position cannot step, as `flat_map`, is listed at its `let` |
| an iterator passed on, or a side of `chain` without positions | its items listed where the chain is made, when its closures change nothing and cannot panic (a constructor or a read-only method of std handed by name included), so that nothing can tell when they ran. A closure that changes nothing but may panic runs early too where both sides are seen to agree: what takes the chain takes all of it (its body hands the parameter to one `for`, `extend` or `collect`, with no `return`, `?`, `break`, indexing, arithmetic, `unwrap` or `panic` of its own), and neither the closure nor that body reaches a file, a stream, a channel, a lock or an atomic, itself or through the program's calls; what differs then is the moment of the same panic, and where the taker and a closure would both panic, which of the two comes first. Where a body calls `into`, `clone` or a method of a trait of the program on a type parameter, every method of the program that could run is held to the same (a `From` only of the type made), as is every `Drop`; a function handed by name counts as called, a `for` over a parameter is the walk of what the caller handed over, and a body of another crate is judged by the effects already found of it. Otherwise a gap, or a copy of the function that walks the chain lazily |
| an iterator of `&String` given to a function generic over what it yields | a list of `String` copies, one per item: Blood takes no view of a loop's item into a list that outlasts the turn, and the function is written for `String` too. Not handled: lending the items as Rust does |
| `Cow<T>` | `T`, where no body of the program asks which of the two a `Cow` of that `T` holds (a pattern, `is_borrowed`, `is_owned`); where one does, every such `Cow<T>` is `rt.Cow<T>`, the value and a flag (`emit/views.blood`). A place that is not turned into one does not typecheck, so it is refused and never guessed. `Cow::Borrowed(x)` of a lent struct of the program is `rt.own(x)`, as its `clone` would be a view again (`borrowed_cow`) |
| `&CStr`, `CString`, `c"..."` | `rt.CStr`, the bytes before the NUL, usable in a constant; `as_ptr` is a permanent copy in C memory, one for each content (`memory.c`); `from_ptr` copies the bytes; `into_raw` is a copy in memory of its own, which `from_raw` reads up to the NUL and frees |
| `&T`, `&mut T` parameter | plain parameter, `mut` parameter |
| local `&mut` alias | another spelling of the place it borrows (`Cx.alias`) |
| an `Option<&mut T>` parameter of a plain function that is written through (`emit/optional.blood`) | as `&mut Option<T>`: the callee stores back what it writes; the caller gives a copy of the place of `Some(&mut place)` and puts it back after the call, or lends on its own such parameter. Gaps: any other argument, a `T` with drop work, the function as a value; `&mut Option<&mut T>` is taken the same way; in trait methods, closures, answers and any other use of the parameter, a write is a gap |
| generic functions, types and `impl` blocks | the same; see Generics below |
| a generic type that holds itself by value or through the variants of a `dyn` enum, or keeps a `Weak` of its parameter or locks a value of it, or has a `Drop` and an `Arc` or `Rc` of it (`Doom<P>(Arc<P>)`), or a `Fuse` of its parameter or a type of a type of one (`Option<<I::Item as Pair>::Second>`), or holds one that does | Blood links no program that uses the first (`blood check` passes it; only `blood build` refuses, with `unsupported link: generic_in_concrete`), and the slab behind a `Weak` or a lock is of one type; a type of a type has no parameter to stand for it (`World.settle` says what it is at the copy). One whose written `impl`s of traits are all of the program's traits, on the type itself, derived ones and `Display`, `Debug`, `Drop`, `Clone`, `Copy`, `PartialEq`, `Eq`, `Default`, `Deref`, `Iterator` and `From` aside, is written once per argument, as a type of its own, `Node_SealedBag`, with its inherent methods and those blocks (`Program.copy_chosen_blocks`), and no generic form beside the copies: a function that names it with its own parameters is copied too (`Program.choose_copied`). Every function that names another such type is a gap (`Program.find_unlinkable`). A type without parameters may hold itself; recursion through a counted handle, a raw pointer, `NonNull`, a `fn` type or `PhantomData` does not count. A `dyn` whose associated types are said (`dyn Future<Output = ()>`) counts only what may answer those types. A generic type that is only made such a `dyn` is refused where a function makes it one: the enum has no variant for it, and it and what holds it stay (`Program.held_by_all`) |
| trait, `impl Trait for`, associated type and constant | trait, `impl`, extra trait parameter, function; see Generics below |
| `Box<T>` | `T`; `Box<[T]>` is `Vec<T>` |
| `Arc<T>`, `Rc<T>` | `T`, a copy per holder, when nothing in `T` changes through a shared reference or has a `Drop`; a type parameter is a gap |
| any other `Arc<T>`, `Rc<T>`, and their `Weak` | a handle to a slot of `T`'s slab, as a shared cell's: clones and drops are counted there, and reaching through it reads a copy of the value, which is a gap where the value holds an atomic or a cell. The type is rewritten as the program is read. One made and at once seen as `dyn` or a slice is made as that; seeing one so later, or putting one inside another, is a gap A `dyn` is counted where a declaration holds a `Weak` of it or an implementation of its trait changes through a shared reference, since a copy for each holder would not be shared. What the declarations count is counted in the bodies too, also where the types that ask for it are then found to be made by nothing |
| `self: Arc<Self>` on a trait whose `Arc<dyn>` is such a handle | the method takes `&self` and then the handle: a field read or a borrow of the value goes to the first, every other use of `self` (`clone`, passing it on, a use as `dyn`) is the second, on the same count. A call on an `Arc` that is no `dyn` is a gap |
| `self: Arc<Self>` on a trait whose `Arc<dyn>` is a copy | the method takes `self` by value |
| `Arc<dyn Fn>` of a signature some stored closure of which holds a value with drop work | a counted handle, in the declarations as in the bodies: which signatures those are is known once the bodies are read, so the declared types are looked at again then |
| a call on a `dyn` that has no translation, through a pointer the trait has an impl for (`Pin<Box<dyn Body<..>>>`) | a gap that names the method |
| `Arc::as_ptr`, `Rc::as_ptr` of such a handle, cast to a number at once | a number made of the slot and of which slab it is in: never 0, the same for clones. An `Arc` of a type parameter is a gap |
| `Arc::into_raw`, `Arc::as_ptr` kept as a pointer, `from_raw`, `increment_strong_count`, `decrement_strong_count`, `Rc` alike, of such a handle | the pointer is that number, 16 to a slot and beyond what an address can be, so it may be compared, cast and given to C: `into_raw` keeps the count, `from_raw` takes it back, the other two count up and end a holder. Reading through it is not translated. An `Arc` held as its value, or of an atomic alone or a `dyn`, is a gap |
| `Rc<RefCell<T>>`, `Arc<Mutex<T>>` | `rt.Handle`, a slot in the slab of `T`, which has a constant such as `CELL_Vec_str`; see Shared cells |
| `RefCell::try_borrow_mut` on such a slot | the loan `borrow_mut` makes, or `Err(rt.BorrowMutError)` where that would panic; `try_borrow` is the loan `borrow` makes, or `Err(rt.BorrowError)` |
| `Mutex<T>`, `RwLock<T>`, std's and `lock_api`'s, owned by one value | a slot of their own in the same slab, so what holds one can sit in an `Arc` as a plain value |
| a `RefCell<T>` field of a struct that derives no comparison or `Hash`, `T` naming no type parameter | a slot of its own as well, so that `&self` changes it. A clone of the struct copies the contents (`recopy`); `Debug` writes `RefCell { value: .. }`, or `<borrowed>`; a derived `Default` is written out, with slots of its own |
| the same where `T` lends bytes, as der's `RefCell<BufReader<'i>>`, in a struct without a derived `Debug` | the field is the `T` itself, as no cell keeps a view: `borrow()` used at once is `&self.f`, `borrow_mut()` through `&mut self` is `&mut self.f` (`World.reach_lending_fields`). One written through `&self`, kept in a local or borrowed twice in one call is a gap |
| a `&RefCell<T>` parameter (function, method, trait method, fn type) where some `Rc`/`Arc<RefCell<T>>` is held, `T` naming no type parameter | `rt.Handle`, lent without a count; an `Rc`, or a struct's field (a slot), is passed as it is. A `RefCell<T>` that no handle holds, lent there, is a gap |
| a local `RefCell::new(..)` used only through its methods or captured by closures | a `std.Slot`, borrowed as a field's slot is, so a borrow Rust refuses panics (`World.own_local_cells`) |
| `bytemuck` | mapped: `cast_slice` and `bytes_of` write a value's parts out in order, little-endian, into a list of its own; `Pod` and `Zeroable` impls, derived ones among them, are left out. A gap: every other call, `cast_slice_mut` among them; Rust's panic on a misaligned cast is not kept |
| `ahash` | mapped: `AHashMap` and `AHashSet` are `std`'s `HashMap` and `HashSet`, whose order neither promises. A gap: its hashers used directly |
| `ringbuf` | mapped: a `HeapRb<f32>` is its size until `split`, which makes one slot of the runtime with two numbered ends; `push_slice`, `pop_slice`, `clear`, `occupied_len`, `vacant_len`, `is_empty`. The slot is given back when both ends are dropped. A gap: rings of other values and every other call |
| `itoa` and `zmij` | mapped onto Blood, not translated: a `Buffer` holds nothing, `format` answers a `str` of its own with the integer, or the float as `zmij` writes it: the shortest digits, the even one of two as near (where `std` takes the upper), a point from 10^-5 to 10^15 (`f32`: 10^-6 to 10^12), else `1e+30`. `format_finite` of a number that is not finite has no promised text there either. Any other item of the two is a gap |
| `slotmap` | mapped: a `SlotMap<K, V>` is a `HashMap<K, V>` beside the allocator of its keys, a slot and its version with the slot freed last used again first, so `get`, `get_mut`, `remove`, indexing and the end of its values are a map's; `insert`, `len`, `is_empty`, `contains_key`, `Key::data` and `KeyData::as_ffi`. A gap: iteration, which would not keep the order of the slots, `IndexMut` and every other call |
| `hashbrown` | mapped: `HashMap` and `HashSet` are `std`'s. `HashTable<T>` is `rt.HashTable<T>` (`runtime/tables.blood`): open addressing over slots that hold the places of values kept dense, with their hashes, so the hasher closure is never called; a bucket's number is its slot's. A probe is written out where it is called, `eq` inlined in a walk of the buckets of one hash. An entry is its bucket or, vacant, its hash, and is asked of the table it was taken from. A `&mut` into the table may only be written through and read. A gap: values with drop work, shared handles or cells; an entry whose table is not seen; `raw` |
| `bytes` | `Bytes` and `BytesMut` are mapped (`emit/text.blood`), the rest of the crate translated. `Bytes` is `rt.SharedBytes` (`runtime/collections.blood`), a counted block of bytes that is never written, where a part of it starts and how long it is, so `clone`, `slice`, `split_to`, `split_off`, `truncate` and `advance` copy no bytes and the last holder frees the block; making one from a list or text, `freeze` too, copies once. `BytesMut` is `rt.ByteBuf` (`runtime/io.blood`), a list of its own and where its value begins: its parts are exclusive in Rust, so a split copies the smaller part, and `reserve` does nothing. The crate's `impl Buf` and `impl BufMut` for them are translated as its own code, their calls on the two mapped like any. `BytesMut`'s own `put_u8`, `put_i8`, `put_bytes` and `put`, which write raw memory in the crate, are written as what they do to the list. Gaps: its `put` of a `Buf` other than these two and `&[u8]` (a trait declares no `chunk`), a `Bytes` given to `put` by value (the drop work of a value passed to a call), a `&[u8]` read through `Buf`, directly or by a generic function (Blood refuses what is written), `capacity`, `unsplit`, ordering and hashing, `from_owner`, `try_into_mut`, `slice_ref`, and deriving `PartialEq` or `Hash` on what holds a `Bytes` |
| `parking_lot`, `lock_api` and `try_lock` | mapped crates: their `Mutex`, `RwLock`, guards and `parking_lot`'s `Condvar` are those of `std`. `try_lock`, `try_read` and `try_write` answer the guard or nothing, their `_for` forms try until the time is out, and `into_inner` takes the value out of its slot. A dependency's impls of `lock_api`'s traits, raw locks of its own, are left out. `MutexGuard::unlocked` lets the slot go, runs the closure and takes it again. `parking_lot`'s `RawMutex` used by itself is an `AtomicU8`, 1 while it is held (`lower_raw_locks`): `lock` swaps in 1 until it was 0, waiting 50 microseconds between tries, so waiters are not served in turn; `unlock` stores 0, from any thread. `TryLock` is such a `Mutex`, whose `try_lock_explicit` is its `try_lock` where the orders are written there and it takes them. `Mutex` of `spin` is one too, which sleeps where that one spins, the rest of `spin` translated. A gap: `Debug` of it, `try_lock_order`, `map`, `get_mut`, and `is_locked` and the timed and fair calls of a raw mutex |
| `moka` | a mapped crate: a `future::Cache` is the runtime's `MokaCache` (`runtime/mapped_crates.blood`) in a lock slot, which its clones share. `builder`, `max_capacity`, `time_to_live`, `build`, `new`, `insert`, `get` (a clone), `invalidate`, `entry_count`, `run_pending_tasks`; any other is a gap by name. None waits: the lock is taken for the one call, its arguments worked out before, and never held across an `.await`. An entry ends `time_to_live` after its last insert and is never answered after that. Over `max_capacity` the oldest insert goes, where `moka` picks by how often each is asked for, so which entry is lost differs. `entry_count` is exact, `moka`'s only after `run_pending_tasks` |
| `dashmap` | a mapped crate: a `DashMap` is a `Mutex` around a `HashMap`, its methods `new`, `default`, `contains_key`, `get`, `get_mut`, `entry(..).or_insert`, `len`, `is_empty`; any other is a gap by name. One lock where Rust has one a shard, so a guard is followed only where nothing but plain operators (and calls of std on numbers and text) happens while it lives and it answers no reference: otherwise Rust might go on where the translation would wait for ever, and that is a gap. A call of `len` and the like has the lock for itself alone. Order of iteration is promised by neither. `parking_lot_core`, which only it and `parking_lot` use, is left out with it |
| `anyhow` | a mapped crate: an `Error` is the `dyn Error` enum, a context on it the variant `Context` of message and cause, so `source` is the chain (`anyhow.blood`). `new`, `msg`, `?`, `anyhow!`, `bail!`, `ensure!`, `context`, `with_context`, `chain`, `root_cause`, `source`, `downcast_ref`, `is`, `{}`, `{:#}`, `{:?}` and `main` answering one print as the crate does with `RUST_BACKTRACE` unset: there are no backtraces. Gaps: any other method, `{:#?}`, a downcast to a text, a message that is itself an error or, outside `context` on a `Result`, one with a source, the error as a `dyn Error` of its own, values with shared handles; values with drop work are told (see `dyn Error`). `{:?}` of a context taken out of `chain` panics, as does `{:#?}` of a value that holds the error. `context` and `with_context` are one call, `x.map_err { move error => ..context("..") }` or `ok_or`, where the message is a constant or is worked out without giving anything away; else a `match` (`on_error` in `errors.blood`) |
| `eyre`, `color_eyre` | mapped as `anyhow` is: an `eyre::Report` is the same value, `wrap_err` is `context`, `eyre!` is `anyhow!`. `{:?}` of a `Report` (`?err` of `tracing` too) and `main` returning one are gaps, as `eyre` adds where it was made and `color_eyre` prints a report of its own; while they are, `color_eyre::install` does nothing. Its panic hook is not installed: a panic keeps its exit status, and its message differs |
| `zerocopy` | a mapped crate, its traits markers: no impl of one is translated, nor what its derives put into one. `FromBytes::read_from_bytes`, `ref_from_bytes` (also of `[T]`, answered as a list), and their `_prefix` and `_suffix`, read the value out field by field, at the offsets of its layout, failing where Rust does on size. `IntoBytes::as_bytes` (a list of the bytes, a copy) and `write_to`, `write_to_prefix`, `write_to_suffix` write it the same way, of a type without padding only, which is all Rust takes. Types: `u8`, `i8`, `u16` to `u64`, the little-endian `U16`, `U32`, `U64`, arrays and `repr(C)` structs of these; a `ref_` read only where the alignment is 1, as where a list lies cannot be asked, so a gap rather than Rust's alignment error. What its error says is not kept: formatting it is a gap. `transmute!` is std's. Every other entry point (`zero`, `TryFromBytes`, `Ref`, `mut_from_bytes`) is a gap by name |
| `rkyv` | a mapped crate, with `rancor`, `bytecheck`, `munge`, `ptr_meta` and `rend`. `to_bytes` and `from_bytes` are written out per type they are given, in the bytes of rkyv 0.8 with its default features (little-endian, aligned, 32-bit offsets): each list's items in field order with zeros up to their alignment, then the struct at the end, per list an `i32` offset from there and a `u32` length. `from_bytes` checks size, alignment and that each list lies behind the one before and in front of the struct, as `bytecheck` does; the bytes are taken as aligned, as those of its `AlignedVec`, which is a `Vec<u8>`, are. The error says one fixed text: Rust's names addresses. Only a struct that derives `Archive`, without `#[rkyv(..)]`, with fields that are all `Vec` of `u8` to `u64` or of tuples of them; any other type, `access` and naming an `Archived` type are gaps by name. What the derive writes is left out |
| `generic_array`, `typenum`, `hybrid_array` | mapped crates: a `GenericArray<T, N>` is a list of `N` items, `N` kept from the type: `default`, `from_slice` and `clone_from_slice` (which check the length, as theirs do), `as_slice`, `from` and `into` of an array of its length; `Copy` where its items are. `Unsigned::USIZE` and its kin of a closed type are literals. A number written as a type (`UInt<..>`, `PhantomData<U32>`) is `()`; copies are still told apart by it. Where the length or the number is a type parameter's, the function that asks it (`default`, `USIZE`) is copied per type given, where it is a literal. An `Array<T, N>` of `hybrid_array` is the same list: also `Array([..])`, `try_from` and `try_into` of a slice (which check the length); `{:?}` writes `Array([..])`, for which a generic function that formats its parameter is copied. Anything else of the three is reported |
| `cpufeatures` | mapped: `get` and `init` of what `cpufeatures::new!` writes answer that the processor has none of the features, so that `sha2`, `aes`, `chacha20` and the like take their portable backend, the same answers but slower: not all of the intrinsics of the others are translated. A `cpuid` any other code makes is the processor's |
| `Deref` and `DerefMut` that borrow a field | the field, at every use |
| any other `Deref` | a method, called where Rust calls it; refused if what it lends can change through a borrow. Such a `DerefMut` is a gap |
| a `move` closure bound to a local that every way through the rest of its block gives to a call just once, as `if later { send(Box::new(job)) } else { spawn(job) }` (`closures_given_once`); a closure that takes nothing and is only put into a `Box`, `Arc` or `Rc` is written in each of them | written out where it is given: what it captures was moved, so nothing changes or ends in between. Only where every capture is a whole local that is never assigned, nothing leaves the block before, and the local is not called itself |
| closure passed to a call | inline `{ x => .. }`; one bound to a local or returning early becomes a function taking its captures |
| `self.read_atomically(\|p\| ..)`, `self` a struct that lends a slice and `p` it again; and `read_byte(input, \|b\| byte = b)` beside such an `input` | the body of the function where it is called, with the closure's where it calls that, once (`World.write_lenders_here`): Blood gives no closure such a holder `mut`, nor through a call of a local one. Not where either returns early, where the function panics by itself or indexes, or where it hands the closure on: those stay calls, which `blood check` may refuse |
| `nodes.iter().find(\|n\| n.up)`, also behind `filter`, and `last`, `min_by_key` and the like, which answer a reference | `for node in nodes { if node.up { found = .Some(node); break } }`: what `for` lends of a list it walks as it lies lasts as long as the list where it is only kept in a local. By position where the source is walked another way |
| the entries or values of a `BTreeMap`, and `text.bytes()` | `for entry in entries { .. entry.0 .. entry.1 }` over the list that `entries_cloned` makes, and `for b in std.bytes.of_str(text)`. By position where an adapter counts, turns round or pairs them |
| `text.split(' ').nth(1)`, `list.iter().next()` and `.last()`, with nothing between | `rt.get_text(parts, 1)`, `rt.get_view(list, 0)`, `rt.last_view(list)` (`World.at_place`), as `list.get(1)` is. No copy that the loop did not make |
| `for part in &cmd.parts { self.walk(part) }` where `walk` may keep `part` in `self` | walked by position, `for i in 0..cmd.parts.len() { this.walk(cmd.parts[i]) }` (`World.kept_by_position`): Blood lends what `for` walks for one turn, and an element by its index as long as the list. No copy. A list that ends with its loop, as a sorted `Vec<(usize, &T)>`, is a gap |
| `items.iter().cloned().map(Into::into).collect()` and `items.into_iter().map(\|i\| i.into_owned()).collect()`, items that hold views made into what holds none | the list walked by position, `for at in 0..items.len() { f(items[at].clone()) }` (`World.made_by_position`): Blood takes what comes of an item that `for` walks for a loan of the list. Known cost: a list that Rust takes apart is copied item by item. Not where the answer keeps the items' views |
| `items.iter().map(\|i\| i.copy().into_owned()).collect()` in `into_owned(self)`, `copy(&self) -> Item<'_>`, `Item` with a field `&[Item]` | a gap (`World.refuse_lent_again`): Blood takes the owned answer for a loan of the item. Only a deep clone in place of the program's own `copy` passes |
| `digits(input)?.map(\|v\| signed(v, sign))`, an answer that holds a view beside what a closure made, which captures | the body of `map` where it is called (`World.answers_captured`), as for a closure beside a holder: Blood takes the answer for a loan of `sign` |
| `trace_generic(name, step, \|bytes\| .., bytes)`, a function that only gives its closure a lent argument of a type parameter, as asn1-rs has | the closure is called with it (`call_given`); what is left out is a literal or the name of a type |
| `let (rest, data) = content(i, &header)?` where `header`, a local that owns memory, is answered beside `data`, as asn1-rs' `parse_der_any` | the slices are cut from `i` again by where they lie in it (`cut_by_place`, `rt.part_at`): Blood takes them for lent of `header` too. One that lies in the program itself is a constant's and stays where it is (`rt.Mem.lasting`); any other stops the program: it may lie in `header`, where a borrowed `Cow` is a copy. So do the constants of a shared library |
| `if let Kind(b) = obj.content` in a function that answers another slice, `obj` a parameter it owns and uses for nothing else | the parameter is taken apart first, `let Object { content, .. } = arg` (`open_matched_params`) |
| `ExtensionParser::new().parse(i)` through a trait whose input is a type parameter, as nom's `Parser<I, O, E>` for `&[u8]` | the method has a function beside its impl that reads the slice, `ExtensionParser.parse(mut p, i)` (`reads_beside`): of a `move` input Blood takes the answer for a part |
| `match s.data { Cow::Borrowed(b) => Ok(b), .. }` of a local `s`; `f(&mut reader)` for a closure that is given and a local reader over a slice, in a function that returns early | gaps: the `Cow` here has a copy that ends with `s`, and Blood lets no closure write such a local |
| a value whose type borrows, or a constant of it, with a list written out in place (`Zone { types: &[LOCAL] }`), answered beyond the function | a named gap (`World.lends_literal`): Blood 0.0.23 refuses the literal there in every form, a constant's name too, and in a constant an empty list. Not in a function for bytes written as numbers, `&[43, 6]`, which Blood keeps for good, nor for `&[]`, which is `rt.no_items` (`bytes_written_out_and_lent`). Not where the struct holds only lists, which are its own then, nor for an enum that keeps them as values (`enum_that_keeps_constant_lists`) |
| `State { times: cursor.read(8)?, kinds: cursor.read(2)? }`, bytes read one after another off one `&mut` holder | each part is made again from its address (`World.in_turn`), and what is read between them is named where Rust reads it. Only where the holder is found from a parameter, or is a local made over parameters alone (`made_over_params`): the caller then still owns the bytes. Of a holder over what the function owns it is a named gap, as Blood could free the owner too early |
| `input = this.parse(input)?` in a loop where `this` holds a byte; a local that lends a list given `&mut` to a closure that is a parameter; `slice::from_ref` answered by a trait's method (any other function answers a list of its own, `one_item_slice`); `Vec` items that lend, each made into a value that lends | a named gap each (`World.refuse_loans`, `World.made_by_position`): Blood refuses each in every form tried. The cases are `*_gap` |
| `E::from_error_kind(input, kind)` of a trait without `self` that makes a `Self`, as nom's `ParseError<I>` | `from { input }` where an implementation is for any `I`, which text then goes through. A slice given to one is a named gap (`World.gives_up_slice`): Blood takes `move` of a slice for a write through it, and without `move` refuses text |
| `let r = self.ranges[i]` of a `T: Copy`, where the list is lent or written afterwards | `this.ranges[i].clone()`: a `T` read off a list is a view of it in Blood |
| a function that calls a closure and answers what another parameter lends, `item.consume_value(|v| parsed.set_hour(v))`, where every call of the program gives a closure that writes to one local, of one type (`Program.find_beside`) | the function takes that local itself, `mut held: Parsed`, and hands it to the closure, as it does with one that is only read: Blood counts what a closure captures as lent for as long as the answer is. Where the function answers a slice of its first parameter and nothing else, and the closure puts a whole new value into the local, the slice is read before the call and answered after it (`World.rest_kept`) |
| a struct made around a closure and given by value on the spot to a method of its own, `Adapter::new(write_all).write_fmt(args)`, as anstream writes (`emit/unfolded.blood`) | the method is written where it is called: each field is a local, the closure stays the local it was, and `fmt::write(&mut self, args)` is the struct's own `write_str`, given the whole text once. Known difference: Rust hands on a piece at a time, so a writer that fails midway has kept the pieces before. What names the struct as a whole otherwise, returns early, loops or may panic with its place is a gap |
| function that only returns a closure | a function that takes the closure's parameters after its own; the arguments are held where the closure goes |
| `F: Fn`, `impl Fn`, `&dyn Fn` parameter | parameter of type `(A) -> B`, which can be called and passed on but not stored; a `let` that only renames it is it. A method of a trait declares and implements it so too, and a `&mut value` given to it as a `&mut dyn` is held for the call and handed back |
| a `Box<dyn Fn>`, `F: Fn` or `impl Fn` parameter that its function stores (`emit/writeback.blood`): as a field, in std's collections, a channel or a thread, returned, or captured by a closure so stored | the `dyn Fn` enum, into which callers coerce what they give; a trait's methods keep the closure form
| `uuid`: the text of a `Uuid` | mapped onto the runtime, not translated: `encode_lower` and `encode_upper` of `Hyphenated`, `Simple`, `Braced` and `Urn` are one function of the runtime (`rt.uuid_text`), which writes into the program's buffer and answers the text, a copy of what it wrote. `uuid`'s own `Display`, `Debug`, `LowerHex` and `UpperHex` call these and are translated as they stand, so they ignore a width as Rust's do |
| `getrandom` 0.2 to 0.4 (mapped) | the kernel's `getrandom(2)` through C (`memory.c`), all of the buffer or its error, a signal waited out, and no other source and no fallback. Mapped: `getrandom` (0.2), `fill`, `u32`, `u64`, the error with `code`, `raw_os_error`, `Display` and `Debug`; `rand_core`'s `OsRng` goes through them. A gap: `SysRng`, a custom backend, and a dependency renamed in `Cargo.toml`, whose types rustc prints by the new name |
| rayon (`rayon`, `rayon_core` are mapped crates) | a parallel chain is its iterator chain, with the items made by `std.tasks` over ranges of positions (`runtime/thread.blood`) and then consumed in order: the first error is the one by position, and `try_for_each` and `collect` into a `Result` run every item. `install` and the pool's thread count are kept per thread (`memory.c`). Of `current_thread_index` only `is_some` and `is_none` translate: an index no two running tasks share is not kept. `for_each` over `par_iter_mut` alone (or numbered) cuts the list with `par_for_chunks_mut`; any other chain over `par_iter_mut` runs one item after another. Thread names and start handlers are not applied: Blood's workers are shared |
| a mutable part of a list: `&mut s[a..b]`, `split_at_mut`, `chunks_mut`, `get_mut(a..b)` | passed to a call as `mut s[a..b]`, which Blood lends; one a local holds is that range of the list at every use (`emit/views.blood`), which keeps each use a write to the list itself. `as_chunks_mut().0` held by a local is the slice and the length of a piece: a walk gives the pieces, `x[i] = piece` copies it in, and any other use is reported |
| `match block.get_mut(k..) { Some([first, rest @ ..]) => { *first = 1; rest } other => return Err(other.as_deref()..) }` | an `if` that asks for the ends and the number of items; `first` and `rest` are the item and the part where they lie (`items_slot`), and `other`, which is only read, is the part or `None` (`named_whole`). Items after the `..` are a gap |
| `let sizes = match kind { 0 => &mut r.literal[..], 1 => &mut r.dist, _ => return None }`, arrays of several lengths as one slice, as miniz_oxide picks its code sizes (`lend_chosen_parts`) | each arm lends its part, `rt.lent(mut r.dist[..])`, and nothing is copied |
| `let rest = match .. { Some(_) => rest, None => { ..; &mut block[..] } }` | each branch lends its part by `rt.lent`, so what is written through `rest` is in the list (`lend_chosen_parts`) |
| `out.chunks_mut(n).zip(words.map(\|w\| f(w))).for_each(\|(o, i)\| ..)` where `f` is a parameter, given `u32::to_be_bytes` | a loop over the pieces of the list that calls `f` for each word beside its piece |
| a function that answers `impl Display`, its body ending in text or a type of the program without parameters, as `anstyle`'s `render` | a use of its answer has the type of the body and shows that (`World.lower_shown`) |
| function item, `fn(..)` pointer | `fn(A) -> B` value, or a closure literal around the call where Blood needs one. Where a function a pointer type holds needs services, which no Blood `fn` value captures, the type is a `u64` and a call through it goes to a generated function that calls the one the number stands for. A type that also holds a closure or a generic function, or that a generic `fn` type could stand for (one of parameters alone counts in its own crate only), stays a `fn` type and its effectful functions gaps. A function with such a generic pointer type for a parameter is copied per type, so that the shape does not stand |
| a struct's field of a `fn` type that takes `&mut` of the struct's parameter, as `QueueCallback<State>` | a number whatever the argument is, so the struct stays one generic type; a type that is an instance of it is a number too, and a function with the open type in its body is copied per type. A call of one in a function that cannot be copied is a gap |
| `impl<F: Fn() -> W, W> Trait for F`, met by a `fn` pointer type given as a type argument | that pointer type is a struct around the number, and the `impl` is written for it, once per type the program gives (`emit/trait_calls.blood`); a closure where such a type is wanted is refused by `blood check` |
| `impl<AP: Fn(&A) -> B> Trait for Kept<AP>`, a struct that keeps closures, as aws-sdk-s3's `RequestChecksumInterceptor` | written for the `dyn Fn` enums the struct is made with, also behind a `dyn Trait`; one that nothing makes is a gap |
| a trait method that says `&'static` and whose every implementation answers a literal, a constant or a `static` (`World.answers_fixed`) | its row is `from {}`: what it was asked of may be given up beside the answer |
| a trait that `[u8]` or `str` implements whose method answers a struct with a view, `fn chars(&self) -> Chars<'_>` (`World.lends_run`) | its row is `from { this }` |
| a local of a `T: Copy` that is kept, put in a list or changed beside what it was read from (`World.names_copy`) | `.clone()`, as Blood wants every copy of a type parameter's value said |
| `let (part, rest) = match n { Some(i) => self.left.split_at(i), None => .. }; self.left = rest`, and a `match` over parts of `self.left` (`World.hold_before_narrowed`) | the bytes are read before, as a view without a lender named `whole`, and cut by `rt.halves_view` and `rt.part_view`: a part cut in place would be one of the local. Nothing is copied |
| `&self.ids()[a..b]` answered, and `*self = &self[n..]` of a `&mut &[u8]` | `rt.part_view(this.ids(), a, b)`: Blood does not answer a part cut of a call's answer, nor put a part of a name into that name |
| `match void {}` where a reference is answered | `_ => rt.no_view()`: `rt.panic` there would answer a value of its own. A slice answered by a function with no translation ends in `rt.no_list()` |
| text or a slice given for an `impl Trait` of a function copied for the call | as it is: the copy takes it lent |
| a `match` whose one arm gives the whole value on and another takes a part out of it, `Held::Map { .. } => finish(self), Held::Raw { out } => ..` (`World.used_beside`) | the value is not given up to the `match`, and the part is copied out |
| `Ok(self.out)` where `out` is a `&mut` field of a value given up (`answers_kept_mut`) | a gap: Blood keeps no `&mut` in an answer, and a copy would lose what is written through it |
| an iterator of the program over a `slice::Iter` it keeps, whose items are structs with a `&` of the element, as roxmltree's `Attributes` (`Program.hands_out_holder`) | the `&` is the value, a copy: the cursor hands out copies it cannot lend |
| a struct with a stack of what a walk over a tree was lent, `Vec<(&'a Hir, Frame<'a>)>` with `Frame::Concat { head: &'a Hir, tail: &'a [Hir] }`, as regex-syntax's visitors (`Program.hold_walked`) | all of it by value. Each step copies the node it goes to and those left beside it: a list of `n` nodes is copied `n / 2` times over |
| a function that answers `impl Iterator`, or names its `Filter`, `Map` or `FilterMap` as a trait's associated type, its body `let`s of names or tuples and a pipeline, also one declared inside another function | written out at each call that walks it, so its closures run when Rust runs them; the function itself is not written, and another use of its answer is a gap. It may also assign one field of a `&mut` parameter after the `let` of the chain it returns (clap_lex's `remaining` moves a cursor): what the chain reads of that field is bound before the assignment. But one that only filters a slice by functions that change nothing and cannot panic is also written as the function listing what it yields, a `Vec` of copies, which such a use (the iterator handed on as an argument) gets |
| `impl Iterator<Item = (K, impl Iterator)>`, its body a `map` whose closure makes a tuple with a `map` in it | the iterator within is collected as its tuple is made, since its type has no name in Blood; only where its closure changes nothing and cannot panic, any other is a gap |
| `dyn Trait` | enum `DynTrait` of every implementer (one that lends, as tokio-util's `WaitForCancellationFuture<'a>`, only where something is made one: `World.left_out`), with `impl Trait` (and each supertrait) handing calls on, a supertrait of given type (`trait JwtSigner: Signer<Vec<u8>>`) for that type (`World.super_args`), and `Debug` or `Display` where the trait requires it. A generic implementer with drop work, as one holding a shared handle, makes the enum drop work and counted like any other, and its ending in `dispose` is written where the value is turned into the enum (`generic_ends`); see Traits |
| `dyn Debug`, `dyn Display` | enum `DynDebug` / `DynDisplay` in the root module with a variant for each type turned into it, written as that type is; `char`, values that change through a borrow or have drop work, and type parameters are gaps. One that takes an effect to show, as reading a lock or calling a kept closure, is a variant of its two texts, `{:?}` and `{:#?}`, read where it is given to a call that cannot keep it (`World.said_now`); elsewhere a gap |
| `&mut closure` as `&mut dyn Trait`, where a blanket `impl<F: FnMut..> Trait for F` only calls `self` with its arguments (`emit/lent.blood`) | what the closure captures is a struct of its own, `Held_<closure>`, whose method is the lifted closure; the trait's enum holds it for the call, and what was lent goes back after, so that writes are seen. A generic function that only takes the closure as `&mut S`, `S` bound by the trait, gets its copy for the `dyn` enum and is lent the same. A method of the trait on the closure itself is the closure called. Gaps: any other body of the blanket impl, a capture with drop work or one that is called, and a type parameter that is given the closure any other way |
| `dyn io::Write` | enum `DynIoWrite` in the root module with a variant for each writer turned into it: a `Vec<u8>`, a stream or other writer of std the runtime has, a type of the program with its own `write` and `flush` (what it leaves out is std's). A `Box` flushes and closes what it owns when it ends (`DynIoWrite.dispose`); a writer of the program with drop work is a gap. A `&mut` of one passed as `&mut dyn` is moved in and back; a `&mut` kept in a local is a gap but for a stream, which is its descriptor (`emit/dyn.blood`) |
| `io::empty()` | `rt.IoEmpty`, a reader like the others; `{:?}` of it is a gap |
| `Stdout`, `Stderr` and their locks as a `dyn` of a trait of the program | one runtime type stands for all four, so the trait's enum has a variant for each and calls the block of that one. What a method of `DynIoWrite` needs is worked out from what its writers' methods need |
| `dyn io::Read` | enum `DynIoRead` in the root module, as `DynIoWrite`: a reader of std the runtime has, or a type of the program with its own `read` and nothing to end (`emit/std_dyn.blood`). `read`, `read_exact`, `read_to_end`, `read_to_string`; what a reader leaves out is std's loop over its `read`, with other buffer sizes than std asks for. A `&mut` lends: the reader goes in and back, so its position moves. A `Box` owns its reader, and `dispose` closes what that holds. Gaps: `take`, `bytes`, `&[u8]` as a reader |
| `dyn Error` | enum `DynError` in the root module with a variant for each type turned into it, and `Message` for a `String` or `&str` boxed by `?`, `into` or `from`; written as its type is, `source` as its type answers it. A generic error that holds a `dyn Error` itself, as clap's `Error<F>`, is copied per argument (`errs_over_errors`). A downcast, a type parameter, `&mut dyn Error` and a value that changes through a borrow are gaps; for drop work see the next row |
| an error with drop work, as `ureq`'s `Error::Status(u16, Response)`, made a `dyn Error` or an `anyhow::Error` (`emit/told_errors.blood`) | it is told: `{}`, `{:#}`, `{:?}`, `{:#?}` and `source` are read once, at the conversion, and the value ends there. **Known differences**: its file or socket closes when it is made a `dyn Error`, not when that is dropped; and a `Drop` written by hand that does nothing but log runs then too. Any other `Drop` by hand among what it can hold (every reader where it holds a `Box<dyn Read>`), a closure, or a type with parameters is a gap. An error without drop work that shows bytes lent from memory, as `rustls-webpki`'s with its algorithm ids, is told the same way; one that shows an atomic or a lock is a gap. The fields without drop work are kept beside the texts: `matches!(e.downcast_ref::<Error>(), Some(Error::Status(404, _)))`, or `if let` alike, is answered where no pattern names a part that ended or the whole; every other downcast to it, `is` too, is a gap. A width, precision or sign in its format panics |
| `dyn Any` | enum `DynAny` in the root module with a variant for each type turned into it or asked about, named by the type's identity as `TypeId` is, so `usize` and `u64`, `Box<u64>` and `u64`, or `Arc<u32>` and `Rc<u32>` are two: `Ty.told` keeps what Blood's spelling drops. The same type has one id however its path was written, and a function that asks a type parameter's id, directly or through calls, is copied once per id, so that `String` and `PathBuf` are two copies (`tests/cases/type_id_across`). A type it does not keep apart, a lock or cell handle, a guard, or a `dyn` of a program trait, has no identity and is a gap. `is`, `type_id`, `downcast_ref` and `Box::downcast` match on it. It holds a copy, and so does what a function answers out of one: a part of that answer, `bag.load::<T>().and_then(|t| t.part())`, is a copy too (`World.lent_by_a_copy`, `tests/cases/kept_defaults_and_specs`). A value with drop work, as one with a `Mutex` in it, may be lent as `&dyn Any`: the copy names the same slots and is never ended, which its owner does (`tests/cases/any_lock`). A value with cells of its own, one with drop work in a `Box` or `Arc`, `&mut`, `downcast_mut`, and a type parameter coerced in an implementation of a generic type are gaps; with `Send` and no `Sync` it is the payload of a panic, which holds nothing. A value with something to end, a `Drop` or a handle, is ended by `DynAny.dispose` once some `Box<dyn Any>` of the program is given one (`Program.kept_any`, `emit/stored_ends.blood`); one in an `Arc<dyn Any>` is a gap |
| `next` of an iterator of the program that asks a `TypeId` of the iterator's parameter, or calls what does (ConfigBag's `ItemIter<T>`) | copied per type, and so is an `impl` that reads one over its own parameter (`Program.block_needs`); a loop steps the copy (`World.next_name`), one over what `into_iter` answers is a gap |
| `struct Mac<D: Eager> { core: MacCore<D>, buffer: Buffer<<MacCore<D> as SizeUser>::Size> }`, whose size `MacCore`'s own block takes from the core of `D` | a copy of each type per digest (`Program.note_deep_types`): no head can name what a type's block says two steps down, and in a copy it is known. Not where the type is given the first step, `Flat<A, A::Output>`. `U32` and the `UInt<..>` it stands for name one copy |
| a method `where Self: Restart`, on a `Wrap<Quiet>` whose block asks `T: Restart` | that method stops, with the reason (`World.ruled_out`): Rust has none there, nothing can call it, and an `impl` in Blood has to have each. It is in no count, neither as a gap nor as translated: the report lists it on a line of its own, `not in Rust:` |
| an associated type of an associated type, `<T::Storer as Store>::Returned`, whose bound stands in the trait | what the one trait with a type of that name says for it (`World.project_further`) |
| an impl with only constants for a type that a `Drop` needs, as `Rounds for R8` in `BlockRng<ChaChaCore<R8, _>>` | kept though the program names it nowhere (`Program.keep_told_blocks`): the drop of every struct is written |
| `xs.get(i).copied()` of a list of references, as the answer | the view `get` lends |
| a part put into a `&[T]` field of a struct kept as a value, by `=` or `mem::replace` | a copy of it, `.to_vec()`: the field is a list of its own there (`World.lists_in_field`). What `mem::replace` took out and is only put back is moved back |
| `mem::replace` or `take` of a value that refers to a struct with a list of references, kept as a value (aws-smithy-schema's `Option<&'static Schema>`) | the value itself: an enum with `&'static` fields holds what they lead to, a list as a `Vec` of its own (`hold_by_value`), as a struct does. Statics that lead back to themselves through such an enum are a gap (`World.leads_to_static`) |
| a `&'static LazyLock<T>` that a struct keeps, as aws-smithy-schema's `Schema` its traits (`World.lent_lazy`) | the `T` itself. One made of a `LazyLock` static is a gap: Rust makes that value only when it is read |
| a tuple that a function answers with a `&'static` in it (`owns_lent_pair`) | a tuple of values: Blood lends no static inside a pair |
| a generic default of a trait that takes `self` by value, for a struct that holds a `&mut` (serde's `collect_str`) | takes it by `mut`, as the methods of the `impl` do, and lends it on to those it calls (`World.hands_back_self`, `lend_handed_on`): what they write comes back to the caller |
| a method that ends by making a holder over what a `&mut` field of `self` points at, `JsonArrayWriter::new(self.output)` (`Program.find_own_makers`) | the holder takes the value, and the caller puts it back into that field before `self` is next used; of `object.key(k).start_array()` into `object`'s |
| a method that looks for something with `?` and answers `Some` of a struct with a `Drop` that borrows a field of `self` around it, `while let Some(tag) = decoder.next_tag()` (`World.open_found_holders`) | written at the call: the search, then the struct in the block that hands the value back. In a `match`, `if let` or `while let` only; another use is a gap |
| a struct with a `&mut` field and a `Drop` of its own, in a local (`World.end_holder`) | its `drop` runs on the local on every way out, and the value goes back right after it, before what lent it ends |
| `drop(x)` of such a struct | it ends there and hands back what it was lent; where only some paths drop it, a flag says whether its `Drop` is still to run and the value goes back at the end of the block, with a copy before a way out in between; refused where the owner is named after it |
| a function that makes a holder over its `&mut` parameter | the value is taken and an empty one left (`World.takes_into_holder`): `std.mem.take` for a text or a std collection, an empty one written out for a struct whose fields all have one (`World.cheap_empty`); any other is copied. One that may fail takes it inside its `Ok`; given as a value it is a gap, as nobody would put the value back |
| a function that ends by calling such a maker with its own `&mut` parameter, as data-encoding's `new_encoder(&self, output)` (`Program.find_passing_makers`) | a maker too: the value goes on through both, and the caller puts it back. A gap where it leaves early, or an argument is no parameter |
| an `Option<&mut T>` field of a struct with a `Drop` that a method takes by value, as aws-smithy-xml's `ElWriter::finish(mut self)` (`World.open_cell_options`) | `Option<u64>`, the number of the cell that the value is in, which whoever lent it takes it back from: `take`, `unwrap` and `if let` give the number, and a write through it is one in the cell. A method that only answers `self.doc.as_mut().unwrap()` is written where it is called. The struct it is made from keeps its `&mut` in a cell too. Refused where what is given is in no cell, and where the struct has an `impl` of a trait but `Drop` |
| a derived `Debug` of a struct whose `&mut` is kept in a cell | what the cell holds, read as it is printed: `fmt_debug` is called by name, as an `impl` of a trait has no effects (`World.fmt_reaches`) |
| `from_raw_parts_mut(x.as_mut_ptr().add(k), n)`, or without `mut`, as the answer of a function whose parameter `x` is a slice (`lower_own_part`) | `x[k..][..n]`. A part that is not within `x` panics, where Rust has no rule for it. Held in a local first, a gap |
| a trait method that takes `self` by value and answers a field of it, bare or in `Some`, on a value that holds a slice (`World.open_held_answers`) | that field, written at the call: Blood lets no function answer a view as a `T` of its own. A longer body is refused by Blood |
| `dyn Iterator<Item = X>` | enum `DynIter_X` of the chains boxed as one; see Iterators as objects |
| `dyn Fn` outside a parameter | an enum per signature with a variant for each closure or function coerced into it, holding copies of the captures, and `call`; one that changes what it captured is a gap, unless it runs once. A signature that some closure holds a value with drop work under ends what its variants hold: `dispose` of the enum, which every holder calls as it does for any value with drop work, ends the captures in order (`Program.note_stored` finds the signatures before anything is translated, also for a closure handed to a generic `F: Fn` parameter whose function stores it, where that function is in the same crate; a `FnOnce` over such a value ends them in its own body, as calling it takes the box, and `dispose` ends one never called). Known difference, under every other signature: where all that ending a capture does is giving back slots (an `Arc` over a lock), the closure keeps the handle and the slot is never given back; the report names each place. Reading that `Arc`'s count, a closure made in a loop, and a capture whose end does more are gaps |
| `Into::into` or `From::from` given by its name to a type of the program that keeps it, as `body.map_err(Into::into)` (`World.lower_kept_conversions`) | the stored `dyn Fn` of its signature, as a closure kept so: its variant calls a function written beside the caller, `.._converted`, that makes the conversion. Gaps: a body that names it for two conversions, since the type says only which function it is, and any other function kept so by its name behind a `dyn` |
| `let (_ctx, _cfg) = (context, cfg);` of references that variables hold, to names nothing reads (`drop_unread_lends`) | nothing, or a `let` for each name that is read: moving a reference does nothing in Rust, where in Blood it would take what a `mut` parameter holds |
| `Box::new(move || self.provide(n))` kept by the program, where `self` is a reference and the stored closures of that signature end what they hold (`World.retains_lent`) | the variant holds a copy with handles of its own, made once per closure, which its end gives back; the owner keeps its value. Gap: a value with a `Drop` in it, which would run once too often |
| `&self.signer` answered as a `&dyn Sign`, by every implementation of a trait's method in all crates (`own_dyn_answers`), or in a `Some` | the `DynSign` itself, around a copy of the field, made at each call. A part that shares a cell stays a view |
| `&EMPTY` answered by one implementation of a trait's method, a part of `self` by others (`World.lends_constant`) | a copy by every one, made at each call: Blood lends no constant. A value with a cell or a `Drop` in it stays a view |
| `impl io::Write` or `io::Read` of the program | the methods it writes are functions of its type, which calls on the type reach, copied for each type a generic one is given where it calls a method of the parameter's. `read_to_end`, `read_to_string` and `read_exact` that it leaves out are std's loop over its `read`, with other buffer sizes than std asks for (`World.read_whole`), and a reader made for the call ends with its statement. So are those of its `io::Seek`; `stream_position` and `rewind` that it leaves out are a `seek` of its own (`World.lower_own_seek`). A call of another one the trait would give by default, and the type used where the trait is asked for as `dyn`, are gaps |
| a hand-written `Debug`, `Display` or `Hash` of a generic type whose `impl` bounds no parameter by them, as of a struct that only names them in `PhantomData` | holds for any arguments, so a call on it asks nothing of them |
| `Range`, `RangeFrom`, `RangeTo`, `RangeFull`, `..=` held as values | structs of `rt` with Rust's fields, sliced by their ends |
| `Drop` | explicit `T.dispose` calls at every scope exit, `return`, `?`, `break` and reassignment; a value that moves on only some paths is copied out there and guarded by a flag; what cannot be placed exactly is a gap . A `Drop` that only takes its own value apart (no references, cells, statics, raw pointers or calls that could be seen, closures, `vec!` and `drain` among what it may use; no value in it has a `Drop` or handle of its own) is not run. Such drops are there to spare the stack: a value 100,000 deep still ends in Blood without one |
| a field with drop work moved out of a struct whose name, a local's, a parameter's or an arm's, is only used for its fields; `..base` in a struct update | the local is bound field by field, listed last first, so that what stays ends in the order of the fields (`World.split_moved`); a loop's binding is not split, nor one a closure takes from. A struct update moves everything with drop work out of its base where no given field has any and the type has no `Drop`, and is a gap elsewhere |
| `Next { clock: self.clock }` where `self` ends later as a whole, for what else in it has drop work | the part is a copy, `this.clock.clone()`: Blood ends no value that a part was moved out of (`World.leave_parts`) |
| `match &self.name { Some(v) => Some(v.as_ref()), None => None }`, `self.name.as_ref().map(AsRef::as_ref)`, and the arm of a `dyn` | as it is, and the method called lends from a view, `fn Name.as_ref(this: view Name) -> [u8]`: what an arm binds is a local to Blood, and what a plain receiver lends ends with it. Only the methods that some arm answers with are so, which the whole program tells (`World.note_lent_on`, `lent_if_asked`). So is `&self` of one that gives a field of it to a builder of a struct with a reference to a struct (`built_over_self`) |
| `match self { Client(io) => { let (io, session) = io.get_ref(); (io, &session.common) } .. }` | both `get_ref` lend from `this: view ..`, the one called and the one written: the pair is lent by what the arm binds (`World.note_lent_on`) |
| `fn part(&self) -> Option<(u16, &[u8])>` of a trait | the trait lends from `this: view Self`, as for `&[u8]` alone, so that an arm of its `dyn` may answer with the loan (`World.lends_struct`) |
| `OctetStringRef::new(match scheme { Aes128 { iv } => iv, Des { iv } => iv })?`, arrays kept in the answer | each arm hands its array to a function that lends from its parameter, `try_from_lent(iv)`: `iv[0..]` is a loan of the arm's local, which ends with it (`World.array_of_arm`) |
| `iter.into_iter().collect()` into a list of what the caller has listed already | `let set: Vec<..> = move iter`: a loop would copy each entry, and end what the entry borrows (`World.walked_whole`) |
| a function that is not translated, whose answer would borrow | its head says `from {}`: the body only stops, so nothing is lent, and what hands a part of its answer on is not refused (`lends_nothing`). One that answers a `Result` ends in `.Err(rt.panic(..))`, of an `Option` in `.None` (`stub_answer`): with `from {}` alone Blood still refuses a caller that lent it a value of its own, `fn try_from(any: Any) { Held::try_from(&any) }` |
| `fn decode(r: &mut Reader<'a>, ..) -> Result<Self, E>` of a trait, the reader a struct over borrowed bytes | the method leaves its trait and is called by the type, `Server.decode(mut r)`: through the trait Blood takes the call for one that may write the bytes, and refuses it for a reader over bytes that are only read (`World.readers_apart`). One with a type parameter of its own stays in the trait |
| `let whole = Overlapping::new(&mut bytes[..end], 0)?; f(&mut state, whole);` with `f` a function value and `bytes` lent again after, as ring opens a message | `f(mut state, Overlapping { in_out: rt.lent(mut bytes[..end]), src: kept })`: Blood takes `state` for a place where `f` may keep the part. Only where the maker just stores the slice and nothing writes the ends; else a gap |
| `self.key.open(aad.as_ref(), in_out)` as the answer, `aad` a parameter the function owns whose `as_ref` only answers a slice in a field, as aws-lc-rs' `LessSafeKey` | `this.key.open(aad.f0, mut in_out)`: what a call answers counts as lent by all it is given, and `aad` ends here |
| `fn decrypt(&mut self, msg: Opaque<'a>) -> Result<Plain<'a>, E>` of a trait | the trait says `from { msg }`. The dispatch of its `dyn` puts a copy of the value back, `this = .Xor(inner.clone())`: Blood ends the value it moves with what it might have lent (`World.cut_row`) |
| `self.encode_to_slice(&mut buf[..])?.len()`, a method of a trait that answers a part of what it is lent, or an error | `(match Encode.encode_to_slice(this, mut buf[..]) { .Ok(v) => v, .Err(e) => return .Err(e.clone()) }).len()`: Blood takes the error for lent beside the part, and its `?` would keep it past the loan (`World.error_beside_a_loan`) |
| `fn try_from(any: &Any<'a>) -> Result<Self, Self::Error>` that keeps the bytes of `any` | no `from` row: Blood finds by the body that it is the bytes that are lent, and a row `from { any }` would tie the answer to the message. Only a function whose answer names a type parameter of its own has the row; `Self` is none |
| atomics, `Cell<T: Copy>` | `std.sync.Atomic`, `std.cell.Cell`: both change through a read borrow, so `&self` stays as it is |
| an atomic field of a struct | `rt.Atom`, the address of a cell of its own; see Atomic fields |
| `&AtomicX` as a parameter, a field or an answer | `rt.Atom`, wherever the atomic is; see Atomic fields |
| `let t = |a: &AtomicU64| a.load(order)` given an atomic field | each `t(&self.n)` is `self.n.load(order)` |
| a closure of one `&S` answering `&AtomicX`, `S` with such a field, and a `fn(&S) -> &AtomicX` | answers the field's cell, an `rt.Atom`; a named function or anything else handed on as such a function is a gap |
| `[AtomicX]`, `Vec<AtomicX>`, `Box<[AtomicX]>` in a program that has such a list in a `OnceLock` or `LazyLock` static, or in what a `repr(C)` struct with parameters is given | `rt.Atoms`, one block of memory with the atomics side by side; `a[i]` is the `rt.Atom` of that element, and `iter`, `get` and `{:?}` look into the block. It is made from the `Vec` that `collect` or `vec!` answers, and freed where its owner ends; what a static keeps or `leak` answers never is. The other side of a `zip` gives its cells. Arrays stay as they are. `push`, slicing by a range and anything else done to such a list is a gap |
| a name for a place reached through a reference that is later pointed elsewhere, or for the first place of a `mut` reference local | the name holds a value of its own, not the path; through a `&mut` it is a gap |
| A struct with a `&[u8]` or `&str` field whose `&mut self` trait methods answer only success or failure, as serde_json's `PrettyFormatter` with its indent | it keeps its own copy of the bytes, made where the struct is made (`Vec<u8>`, `String`): Blood moves no value that holds a view, and a struct that holds a `&mut` moves the whole. Nothing is handed out of it, so the copy reads alike. A reader answers what it reads and keeps the view |
| `let x = a.get_mut()` of an atomic | a local of its value, stored back as the block is left, where nothing names the owner of the atomic after it |
| `self.rest = &self.rest[n..]` of a `&[u8]`, and what was taken of it before | the part is made again from its address (`rt.bytes_at`, `rt.view`), which has no lender: Blood takes every other spelling for a loan of the holder. Only where the place is found from a parameter: Blood frees an owner after the last use it sees, and a view without a lender would outlive it. Other element types are a gap |
| `let BigInt { data: x, .. } = self`, where `self.sign` is read afterwards | `let x = move this.data` where the function owns `self` (`World.parts_moved_out`), as the pattern would only lend `x`; where it is lent `self`, `x` is `this.data` where it lies, with no copy |
| `fn as_bytes(&self) -> &[u8] { slice::from_raw_parts(self.words.as_ptr().cast(), n) }` | a view of that memory, with a `from` row that names the parameter whose list it is (`World.memory_lender`): Blood sees no lender behind an address and would let a caller free the list first. Of a struct that itself holds a reference there is no row, as the answer may outlast the struct |
| `let left = self.left; self.left = &left[n..]; &left[..n]` | the parts of the local are made again from their addresses as well (`World.cut_answered`), as Blood takes a range for a loan of the local |
| `self.state.split_first().map(\|(&b, tail)\| { self.state = tail; .. })`, and `self.state = state` after a call that was lent `self` | as the row above, the list cut without its lender (`World.split_end`); the kept slice is made from its address where it is written back, so that `self` does not hold a loan of the local |
| `for elem in all { elem.encode(writer)?; }` with a `writer: &mut W` that holds a slice | walked by its positions, `all[i].encode(mut writer)?`: Blood takes the writer to hold a loan of the item, which ends with the turn (`World.beside_slice_holder`) |
| A reader over a `&[u8]` that hands itself to a function value as a `&mut dyn` of its own trait, as the JSON and XML codecs of the AWS SDK do for each member | it keeps its own copy of the bytes, made once where the reader is made (`Program.keep_reader_bytes`): Blood changes no value with a view in an enum. A lend, one for each member, moves the bytes there and back and copies none of them; of the other fields it copies what is no list. **Costs more**: a reader that points itself at parts of its input, as the XML one, copies what `let input = self.input` reads each time a body does that (`World.outlasting`). Lent beside a part of itself, or with another kind of reference in it, it is a gap or keeps the view |
| `self.payload = Some(unsafe { transmute::<&[u8], &'a [u8]>(value) })`, bytes kept for longer than they are lent, as the HTTP binding serializer of the AWS SDK | the `Option<&[u8]>` field is an `Option<Vec<u8>>` (`Program.own_outlived_bytes`): nothing says how long the bytes lie where they are. **Costs more**: one copy of the bytes for each put there, where Rust makes none |
| A reader over bytes, as serde_json's `SliceRead`: a struct with a `&[u8]` field made from a parameter, then read through `&mut self` methods of a trait | the bytes are given apart from their lender (`rt.bytes_at`, `rt.view`): Blood takes such a call to write into what the struct borrows. Only where the answer of the function that makes the reader borrows nothing; a reader over `str`, over a local owner, or whose answer borrows is a gap. A constructor that makes such a reader over a `str` it is given (`StrRead::new`) lends the text as its bytes, apart from it, so the callers keep it as Rust does. A holder of such a reader (`MapKey` of a `&mut Deserializer`) takes its copy with each view made apart, and hands it back field by field. A reader taken by value, as by `from_trait`, has its view made apart anew where the answer holds none: written through there, it would otherwise write through what the caller lent |
| a `&mut &[u8]` parameter that the function only narrows | an `rt.HeldSlice` lent to it, whose field the callee narrows; the caller takes the same range of its own local, or of its field. A part counts whether it is cut there or bound first, by `split_at`, or by `split_first` or `split_last` of bytes, which then answer a view and no copy. Any other slice put there is a gap, as is a trait method and such a function used as a value. `Read::read` on such a slice is the copy and the narrowing written out (`lower_slice_read`), so the copy of a function over any reader for `&[u8]` takes a holder too |
| a local over `text.as_bytes()` that is only ever assigned a tail of itself (`bytes = rest`, cut off by `split_at` or `split_first`) | a position in the whole text: Blood lets nothing be assigned that a view is out of, so the local is read as `text_walked[text_at..]` and the assignment moves the position |
| `self.left = rest`, `left: &[u8]` a field and `rest` cut off it by `split_at`, `split_first` or `split_last`, also behind `?`, `ok_or`, `unwrap` or `expect` | the field is given a view made of the address and length of `rest`, since Blood lets nothing be assigned that a view is out of. Of elements other than bytes `split_first` answers a copy, and Blood refuses the assignment |
| a slice local assigned from another local that a call's answer was taken apart into (`let (x, rest) = parse(left)?; left = rest`) | `left = rest[0..]`: the rest comes out of the call and not out of the local, so no position is needed (the row above is for a tail cut from the local itself), and resliced it keeps its origin, where the plain assignment asks Blood for a copy. Nothing is copied |
| `&mut W` where a copy's `W` is itself a `&mut` | the value, as for `W`: in the parameter, in an enum that keeps its struct by `&mut`, and as the empty value left behind. A struct with a lent slice is copied into its holder, as Blood swaps none out |
| an `if` on a constant `bool`, as `debug_assert!` and `cfg!` leave in a release build | the branch taken; the other is left out as the dump is read, so nothing only it does is translated, counted or reached (`thir/types.blood`). One with a `break` in it stays |
| a `match` guard with effects, one that turns an array or a `Vec` into a slice, calls `contains` or makes a number narrower (`u8::from(bool)` among them), which Blood refuses in a guard | the arms up to it become an `if` chain, tried in order; the rest stays a `match` |
| `?` | Blood's own `?`: Rust errors stay ordinary `Result` values. Where `From` makes another error, `.map_err { move e => .. }?` with the call that makes it. A `match` with an early `return` where something ends before the function is left, or where making the error takes more than one call |
| `map`, `map_err`, `filter`, `and_then`, `ok_or`, `ok` of an `Option` or a `Result` | Blood's own, where what is made has its type written on it: one call by its full name, or one text. A `match` (`World.by_method`) where it is a view, where the error is worked out before the value is looked at and may do something, and where Blood could not tell the type, or a closure answers what is lent |
| `collect` of a list, `extend` with a list written out | a list in brackets, `let quoted: Vec<str> = [quote(a) for a in args]`, with its filter behind `if`, and one `push` for each item (`gathered_at`, `added_at` in `names.blood`), made of the loop once the function is finished. The loop stays where the closure takes several steps or changes something, where the list is read while it is made, and where an item is not cheap to copy |
| names that Rust has none for: what a part of an expression answers, a loop's number | a word for what it is (`Cx.fresh`), that of its type where the word says nothing. They are numbered while the text is put together, and get the bare word back in the finished function where nothing in reach has it, else the first number free (`plain_names` in `names.blood`). A name of the program's own that ends in a number stays |
| the enum of a `dyn Error` or another `dyn` | a variant is named by the last word of its type, `DynError.Io(error)`, with the crate ahead of it where two of one enum would share that, and by its whole path where that is no help (`short_variants` in `layout.blood`). A primitive with a hash in its name keeps it |
| a `//` comment | above the statement, arm or item it stands over. One inside a statement whose own text does not have it, in a chain of calls or first in a branch, goes above the innermost statement or arm around it (`World.unsaid` in `emit/statements.blood`), one that stands by itself between items above the next item. Lost: one in code that is not written, and one ahead of the `use` lines of a file |
| a generic function written once for each set of types | the name in Rust where there is one copy, else that and the first word of its types that tells it from the others, as `token_BufWriter` (`World.last_names`). The whole tag stays where the short name is another item's, a trait's method, or a local's where a function by itself is called |
| a block that only answers what it names, `!(a == b)` | the value itself, `a != b`, and no `move` before a call or a `.clone()` that is an argument (`tidy` in `names.blood`). A block stays where it puts something off to its end or declares a name of the program's, and a turned `<` where a side may be no number |
| `[T; N]` by `array::from_fn`, or a list turned into one, of values that are not copied | `rt.array_N([.. for i in 0..N])`: a helper for each length, as Blood repeats in a list of a fixed length only what it copies |
| `#[derive(Debug)]` | `@derive(rt.Debug)`, a derive of the runtime (`runtime/fmt.blood`), where each field is printed by its own `Debug`; `@rt.Debug(name: .., tuple: true)` says what Rust calls the type and that it is a tuple. The `impl` is written first and folded in the last pass (`World.derive_debugs`), only where it is line for line what the derive makes. Otherwise it stays: a `char`, a cell, a field left out, effects, a type whose fields lead to so many others that the compiler refuses to prove the derive (`far_debugs`, over 500 with the generic `Debug` impls of a very large program) |
| what `#[derive(Deserialize)]`, `#[derive(Parser)]` and other macros' derives write: visitors, their impls, copies of those | a file of its own beside the module's, `net.derived.blood` beside `net.blood`, in the same namespace; its first line names the derives. rustc places it within the attribute (`Program.note_derives`, `World.derived_by`), so an impl by hand stays with its type. A derive with its type on the same line does not tell, and stays too |
| what stands for values of several types: the enums of `dyn`s and boxed closures, calls through pointers; and what holds state: statics, cells, threads | two files beside the root's, `main.shared.blood` and `main.state.blood`, in the same namespace (`World.beside_items`), so that `main.blood` reads as `main.rs`. The enum of a trait of the program's own stays in the trait's module |
| `iter().next()`, `iter().next_back()`, `first_key_value()` and `last_key_value()` of a `BTreeMap`, the same of its `keys()` and `values()`, and of a `BTreeSet` (`lower_tree_ends`) | one copy of that entry: Blood lends none of a tree's keys, so the `Option`, the local it is bound to and a function that answers nothing else hold the values themselves. A value that changes while shared, or has drop work, goes the way of any chain |
| `E: Copy` of a function that some call gives a type Blood moves, as `struct Rejected(&'static str)` (`Program.find_cloned_copies`) | the bound is left out for that function and all that hand their own `E` on to it, and the body clones where Rust copies. A gap: such a bound of an `impl` block, or said by a trait's supertrait |
| `y_out: Option<&mut [T]>` of a plain function (`kept_as_list`) | an `Option` of a list that the caller fills with a copy of the slice and copies back after the call, as for `Option<&mut T>`: two copies of the slice for each call. A gap: a half of `split_at_mut` given so |
| `unwrap_or`, `unwrap_or_else` with a constant; `is_some_and`, `is_ok_and` | `x.unwrap_or(0u64)`, also with a number that a local holds and `x` does not name; `x is .Ok(s) && done(s)` (`emit/chains.blood`). A `match` where the other value is worked out, where what is held is a view, and where the condition takes several steps; `or_else` always, as Blood has none |
| a value that a function only opens, uses and ends, a socket or one with a `Drop` | `defer close(move s)` behind its `let` (`World.defer_ends`), so `?` and `return` stay as in Rust: Blood runs it at every way out, after the answer and in reverse. One that is given on on some path only and has three exits or more gets a flag, `let s_open = true` and `defer { if s_open { close(move s) } }`, lowered by a line ahead of the statement that gives it on, or within it where something before could leave. Closed by hand at each exit as before: one given on at every way, since Blood moves nothing that a `defer` names and a copy is no move, one given on with two exits at most, or in a loop it was made outside of, one written anew on some path, one behind such a one where a way out closes both, a guard, one that lends or holds a view, one in a block that is an operand, as `({ .. })?`, and all in a closure or a task. A value closed once, at the end and with nothing answered, keeps its plain close |
| `r.map_err(\|e\| ..)?`, `o.ok_or_else(\|\| ..)?` whose `Result` takes a `match` to make | that `match` with `v` in one arm and `return .Err(..)` in the other (`left_at_once`), what the closure does ahead of the error on lines of its own; an arm `{ .Err(..) }` counts too, and the `Result` that `with_context` makes on a line ahead. With something to close by hand on the way out the `Result` is made first, as before |
| `step()?;` with something to close by hand on the way out | `if step() is .Err(failed) { close(move s); return .Err(..) }`. An error that the program's own `From` turns is turned ahead of the closes, as in Rust (`World.turned_first`) |
| `return Err(..)` with something to close by hand | the closes and then `return .Err(..)` where making the answer does nothing, cannot stop and reads nothing that ends (`stands_last`), or is an error with a message of plain values and only descriptors are closed (`only_tells`); else `let result = ..`, the closes, `return result` |
| never `errdefer` beside a `?` on a `Result` | that `?` and `return .Err(..)` leave the function past it, within a `try { .. }` too: it runs on `fail` only, and nothing says so where the value is a plain descriptor |
| the last value of a block that closes something | named `result` ahead of the closes, and answered after them. It stands last by itself where it is made of constants, and of numbers and texts of the function's own and questions to them (`stands_last`): nothing that is closed can change it |
| a made-up local, `made_3`, that only carries a value to the statement behind it (`joined.blood`, on the finished text) | none: the value stands there. A list that is filled for a local has that local's name from the start, `x.with_context(..)?` is `let .Some(x) = .. else { return .Err(..) }`, and a call gives its word, `stdin`. A name is kept where it is read again, where something runs in between, and where what it holds would end sooner. A number stands behind one only where an older one of the name is still read |
| `Option` and `Result` methods | `match`, closure bodies spliced in; a closure that returns early stays a function |
| `xs.get(r)` where `r` is a `Range`, `RangeFrom` or `RangeTo` held in a field or a local (`World.ends_of`) | its ends are read from it. A gap: one that a call answers, or a `RangeInclusive` that is held |
| `impl<F> GetFeature<F> for Features where Values: GetFeature<F>`, its body asking `Values`, a concrete type that has the trait once for each argument, as `ring` asks what a processor can | the method is copied for each argument it is asked with, where it is known which block is meant (`World.asked_by_argument`) |
| a parameter that only a bound of an `impl` names, as the `Response` of `impl<S: Service<Req>, Req> Debug for State<S, Req>` | left out with that bound where no function of the `impl` has a use for it: Blood finds no type for it. Else all the bounds stay. A bound by a trait that is for functions, as `F: FnOnce1<A>`, is left out too where no function of the `impl` touches a value over `F` (`without_function_bounds`), with those above it that are for functions and a parameter that nothing else names |
| `#[derive(PartialEq, Hash)]` of an enum that keeps a view (h2's `Name<'a>`) | written out, by variant and then field by field; of a generic one a gap |
| a `&[u8]` field of an enum that holds itself and is cloned (serde's `Content::Bytes`), or of an enum a struct holds by value (`Unexpected::Bytes`) | a list of its own, as `&str` is a `str`: Blood takes a clone of an enum that keeps a view for a view of the source. One copy for each value made. `as_ptr` or `ptr::eq` on a binding of it is a gap; other enums over bytes keep the view |
| a `&[u8]` field of an enum that has text or a list of its own beside it, where a function answers a `Vec` of the enum (`listed_beside_text`) | a list of its own too, since Blood puts no value with both into a `Vec`. **Known difference**: Rust lends the bytes and copies nothing; here each value made costs one copy, and a comment where it is made says so |
| an array of `Option<&[T]>` in a struct, one of which a `&mut self` method is given (`own_put_lists`) | the array has the lists as its own: Blood keeps no parameter in what it is lent, and no view in a cell. An element read is lent (`as_deref`). One copy for each list put there |
| `let rest = self.rest; let rest = &rest[n..]; let (hash, rest) = rest.split_at(k); self.rest = rest` | the parts, and what else of those bytes goes into a struct, are views without a lender (`part_put_back`, `cut_beside`), as for a field that is cut in place |
| `bytes.strip_prefix(kind.name().as_bytes())` | the prefix is named and only its length taken (`World.stripped`): Blood lends the answer of a call by all it is given, so what is left could not be answered |
| `println!("{} {:?}", x.bump(), x)`, `x` shown by a `Debug` or `Display` written by hand | what stands before `x` is worked out first where it may change it: by a `&mut`, a `Cell`, a lock, an atomic or a static (`World.alters_shown`). **Known difference**: a call of the standard library that changes something outside the program, as `env::set_var` or a file written, does not count, so an `x` that reads that when it is shown may show it as it was |
| `panic!` | `rt.panic`, which stops the program. It writes the message with `dbg`, which only a `blood build --dev` keeps: a release build stops without it |
| I/O and other effects | `needs` on each function, computed over the call graph (`emit/effects.blood`); runtime helpers declare their own; trait methods that need effects leave their trait |
| `std::time`, `env`, `fs`, `path`, `io` | runtime helpers named after type and method (`emit/system.blood`); `Path` is `str`; files go through the same system calls as Rust, so errors carry its `errno` |
| `OwnedFd`, `File` | a number in a `rt` struct, closed where Rust drops it by the same pass as `Drop`; `BorrowedFd` is the bare number; `AsFd` bounds are the runtime's trait, which a type of the program implements where it implements `AsFd` |
| `Metadata`, `FileType`, `DirEntry` | runtime structs filled by the same system calls; `read_dir` lists the whole directory at once, as a `Vec` |
| binary crate, `fn main` | `rust_main`, as every `fn main` of the program is named: Blood takes each `main` for an entry. A crate of the list with a `fn main` that no other needs is a program, and the `main` of the package provides every service, calls its `rust_main` and answers Rust's exit status, wherever in the list it stands. Of several, `--program NAME` picks one; else each has a `main` of its own (`blood build CRATE.main`), the manifest names no `entry` (only it could be handed `std.Unsafe`), and the root's says which there are and fails. A package of libraries alone says it holds no program and fails |
| `u128`, `i128` | struct of two halves in `runtime/` |
| transcendental float methods | glibc's libm through `rt.Libm` (`memory.c`), which Rust calls too; `cbrt`, which Rust links itself, is rounded correctly there |
| `NonZero<T>` | `T`, marked so that `new` answers `None`, `try_from` errors and `MIN` is one |
| raw pointer, `NonNull` | `rt.Ptr`, the address alone; arithmetic takes Rust's element size |
| `black_box(&frame) as *const u8 as usize`, and `&raw const byte as usize`: an address that marks how deep the stack is | the address of a frame of the same stack, taken in C; only of a number local, borrowed shared, whose address nothing reads through |
| an atomic method on a place behind a raw pointer, or on `from_ptr` | `rt.Mem.atomic_*` on the address, C's atomics, always sequentially consistent |
| `slice::from_raw_parts` of numbers or pointers | a copy of the memory, where the function cannot answer with it and it is not made a part of another value; where it may, or is, a view of the memory itself (a slice header read through `std.ffi.MutPtr`), which Blood only lets be read. `_mut` of numbers or pointers held in a local whose every use is an element read or written, a cut, `len`, `fill`, `copy_from_slice`, `split_at_mut` or `as_mut_ptr` is `rt.Slice`, an address and a length, worked on in place (`emit/raw_slices.blood`). Lent to a function of the program that keeps no address (one it takes is followed through locals, copies, vector instructions and further functions: `World.stays_inside`; of a function in another crate it is noted as that crate is looked at: `Program.note_memory_back`) and answers no borrow, straight or from the local, whole or a part, it is a copy written back once the call returns (a write is not seen in memory before that); lent as a `&[T]` it is a view of the memory; any other use is a gap (`emit/memory_slices.blood`). Of a struct, a list read field by field, only where the function cannot answer with it |
| `slice::from_raw_parts` of structs or arrays that C lays out | each item read by its fields into a list of its own (`slice_copy`), where what the function answers borrows nothing: numbers, texts, lists, the program's own structs of these (`owned_throughout`). A raw pointer in the answer only where the body makes none out of a reference (`points_into`), as it would lead into the copy; else a gap |
| `s.as_ptr()`, `s[a..].as_ptr()` and `&s[i] as *const T`, where the local `s` is `slice::from_raw_parts(p, n)` and `p` a local that nothing changes | the address in the memory itself, from `p` (`start_in_memory`): `s` may be a copy. The bounds are checked as in Rust. With `p` anything else, as for any other list |
| a function that answers a `&mut [T]` of numbers or pointers, or an `Option` of one, which it makes with `from_raw_parts_mut`, as `Buffer::bytes_mut` of mapped memory | it answers `rt.Slice`, the address and the length (`Program.scan_memory`; a trait's method where every impl makes it so, `trait_memory`), and each caller works on the memory in place, as on a local that holds one. The `Option` may be tested by a pattern, `?`, `ok_or`, `unwrap`, `expect` and `is_some`, or given to a closure that is written in place (`map`, `map_or`, `map_or_else`, `and_then`, `is_some_and`); any other use is a gap. A type parameter without bounds may be what the slice is of. Not for a function with others, or one that is lent a `&mut [T]` |
| `f(from_raw_parts_mut(p, n))`, or a local that holds one, where `f` is a closure: a parameter, a `dyn Fn` or one held in a local | a copy, written back after the call, as for a function (`lend_raw`). Which closure is called is not said there, so it is asked of the whole program (`closures_keep`): if any closure that takes a `&mut [T]` of the same `T`, or a function given by its name, may keep the address, puts the slice into what it captured or answers a borrow, each such call is a gap. What cannot be read counts as keeping it: a trait's method given by the trait's path, a function pointer, a function of another crate without a body here. So does a trait's method that a lent function gives the slice to, and a function of std that puts it, its address or a part of it into something the function was given (`std_stores`) |
| `let s = from_raw_parts_mut(p, n)` of C structs, used as `s[i]` and `s.len()` alone | `rt.Block`, the address, length and stride; `s[i]` is what lies at `block_at(s, i)`, which panics past the end as Rust does, so a write of an item or of a field goes to the memory (`struct_slices`). Any other use is a gap |
| `let to = c.then(\|\| from_raw_parts_mut(p, n))`, handed once to a function of the program as its `Option<&mut [T]>` | the local holds address and length (`option_slices`); the call is lent an `Option` of a copy, written back after it. A function that may keep the slice, or takes the `Option` other than to write through it, is a gap |
| a `Deref` whose body is `slice::from_raw_parts(self.inner.ptr(), self.inner.len())`, as of `memmap2`'s `MmapMut` | `as_ptr` and `len` of it ask for the address or the length alone, without a copy of the memory; `deref_mut` is written where it is called, as the slice of an address it makes: elements and parts are read and written in place, and a function is lent a copy that is written back (`lower_memory_views`) |
| the config bag's `AppendItemIter`, a struct around an iterator that a trait's method is given and answers | a copy (`wraps_given`); a gap where the iterator leads to a reference to a struct, as to the newest layer (`wraps_own`). Its step is known by its name also where that is copied per type, `next_Feature` (`step_name`) |
| `let input = self.input` of bytes in a closure called at once, while `self` is pointed elsewhere | as outside of the closure (`param_behind`): bytes that stay where they are, or a copy where the struct keeps its own |
| `Box::new(codec.reader(input))` as a `dyn`, the reader a type that each implementation chooses | `rt.owned(..)` where the reader keeps its own copy of the bytes (`chosen_with_copy`). A `&mut self` method of the `dyn` is a gap where one of its types lends them |
| `&T` answered where `T` is a `Copy` parameter that no parameter of the function names, as a generic reader of bytes (object's `ReadRef::read_at`) | `T` by value: Blood has nothing to view there (`World.read_by_value`) |
| a trait method that only makes an `Option<&T>` into `*const T` (ash's `RawPtr`), by its body (`emit/optional.blood`) | no code; a C call given its answer is written once for `Some`, lending the struct as any `&T`, and once for `None`, with null. Any other use of the pointer, a second such argument, or a struct C cannot read is a gap |
| `(*p).field`, `(*p).array[i]`, `*p` of a struct | the address is `p` plus an offset: Rust's layout for `repr(C)` and `transparent`, fields by falling alignment for the rest. Read and written part by part; `&mut` of one, and `ref mut` into one, are gaps. In a packed `repr(C)` struct a field may lie unaligned, which a plain load or store of up to eight bytes does not mind; one with a wider field answers only `&raw` of a field. A `&str` there is read as a copy of its bytes, and written with its bytes in memory that is never freed |
| the address of a value that a pattern binds by value, in a tuple `let` or an arm without a guard (`Op::Scissor(r) => f(1, &r)`) | the pattern binds another name, and a `let` right after it gives the value its own: from there it is as any local whose address is taken. In `if let`, or in an arm with a guard, a gap |
| `as_ptr`, `as_mut_ptr` on a list or local array of numbers, or of structs C can lay out | the buffer's address, taken by a C shim; `defer rt.keep(list)` holds it to Rust's drop point. A borrowed list's only where the pointer cannot outlive the call (C is taken to keep none); a local that borrows such a list, or a range of it, counts as the list; a moved list and a `str` are gaps |
| the same on a list that a lock or a `RefCell` keeps, through a guard that writes, `s.state.lock().buffer.as_mut_ptr()` | the buffer's address: the list is taken out of its slot and put back, and its buffer stays while it is that list. Through a guard that only reads it is a gap, as that has a copy |
| the same on a `Vec<u8>` field of a struct at its C address, `(*this).data.as_ptr()` | the address, read in the slot under its lock (`=slab::start`). A list of anything else is a gap |
| `&'a x` given to a function that answers with a C-laid struct holding pointers and living by `'a` (`emit/lend.blood`) | the function takes the address where it goes straight into a field; a caller keeps its own local to the end of its scope (`defer rt.keep`). Temporaries, subslices, references in locals or fields, reassigned or given-away locals, closures, and parameters the function may hand on are gaps |
| a number, `bool`, or `MaybeUninit` of one, of a pointer or of a struct C can lay out, whose address is taken | the local is its address: `rt.alloc` at its `let`, `defer rt.dealloc`, and every read and write through the pointer. One also borrowed mutably otherwise, or in a body with closures, is a gap |
| `MaybeUninit<T>` | `Option<T>`: empty until written; reading it empty panics. Its address and its bytes are gaps |
| `MaybeUninit<Array<u8, N>>`, of numbers and a length a type says, as `block-buffer` keeps the bytes of a hash | the list, 0 where nothing was written, where Rust may read anything (`lower_array_memory`). A pointer made from it in a body and used in the same one is a place in it: `ptr::read`, `write`, `write_bytes`, `copy_nonoverlapping` and `from_raw_parts` read, set, fill, copy and lend that part, and stop where Rust would run past its end. One used in any other way is a gap. A type that keeps such an array, or a `Default` of one, is copied per length |
| `from_raw_parts` of a `&[u8]` as blocks, `slice_as_chunks`, `cast_slice_to_core` | a list of copies of the blocks, or of the arrays where it is seen as `[u8; 8]`s: they are only read. One allocation per block |
| a generic `impl Default` that asks its parameter for a number, as `block-buffer`'s | a function per type the parameters are given, `BlockBuffer.default_U64()`; a derived `Default` of a type that holds one says its fields one by one (`default_impl`, `default_copy`) |
| an `==` that needs effects, as a comparison in constant time | a function of the type, `CtOutput.eq(a, b)`, called where `==` stands. Such a type has no `std.Eq`. Not handled: one used through `T: PartialEq`, or within a list, an `Option` or a tuple that is compared: a gap, and the `std.Eq` then written beside it stops the program |
| an array or a tuple given to `T: Debug`, or shown by a generic type that holds it | `rt/lists.blood` has an `impl Debug` for each length the program gives so, as Blood has none over all lengths |
| `*p`, `read`, `write` | numbers, `bool`, pointers and `repr(transparent)` wrappers of them only, so a write is never made to a copy; `needs { std.Unsafe }` |
| `p.as_ref()` | `None` for null, else a copy of what is there (numbers, pointers, arrays and C-laid structs): nothing may write it while the shared borrow lasts. `as_mut` stays a gap, as writes to a copy would be lost |
| `mem::replace`, `swap`, `take`, `zeroed` | `std.mem`, and a value spelled out with every field zero |
| `std::alloc` | C `malloc` through `rt.Mem` (`memory.c`), which the program's entry point provides |
| a `Vec` whose address went into a struct or an array of the function, and which the function then answers with, bare or in `Ok` or `Some` | `std.mem.replace(mut list, [])`: the local stays, empty, and its `keep` holds the list on every way out. Only where the address goes no further than locals of the function and calls that answer nothing it could be in. A struct that holds both the list and its address is answered as it is, where nothing after the address leaves the function earlier |
| `&x.field` as a pointer, the field a struct that C can lay out, `x` a local that never moves | the address of the field where it lies, `x` kept to the end of its scope |
| a `Vec` whose address is taken and which is then moved once onto a list of the function or into a box made raw | the address of the buffer, which moves with its owner; the list it went to is kept to the end of its scope (`World.put_away`). A `return` between may name nothing that can hold an address, and so the body of a `for` that ends that list; the other branch of an `if` may do with the `Vec` what it likes |
| `as_ptr` on a borrowed slice or list | where it goes straight to a C call, which keeps no pointer, cannot outlive the function, every address taken of the list (or, for `as_ptr`, of a range of it) is used, in a closure that captures the list too, by the call it is given to (one that answers nothing borrowing and keeps no pointer), or every reached caller lends the list as it lies (`emit/lent.blood`, see Spans), who then keeps it to the end of its scope; otherwise a gap, as Blood frees a list at its last use |
| `&raw` of a whole local struct C can lay out, and `ptr::from_ref`, `from_mut` | the local is kept where it is to the end of its scope and its own address is given, so what C writes through it is read back; a struct that copies may be assigned again, as that writes it where it lies; a local bound by a tuple pattern is kept like any other; through a reference parameter it is a gap |
| `&raw` of a reference parameter, or a field of it, that the body answers or stores (a builder linking its own nodes into a `p_next` chain), or holds in a struct it builds | the parameter lends, found in a pass over every crate before any is written (`emit/deref.blood`): callers keep what they pass where it is, and the address is that of their value. A function that hands its parameter on to one that keeps it, and has a pointer of its own that leaves, lends too. A caller that cannot keep it is a gap |
| `&raw` of a number or pointer local, or parameter read only, passed to C | a list of one holding it, read back where C writes; C that keeps the pointer is not seen |
| serde_json's `read::push_wtf8_codepoint` | written by hand (`rt.push_wtf8`, `call_by_hand`): it writes into the spare room of a list through a pointer and then calls `set_len`, which has no translation |
| memchr's `memchr`, `memchr2`, `memchr3`, `memrchr` and `memchr_iter(..).count()` | written by hand (`call_by_hand`): the crate picks SIMD code through a function pointer at run time, which has no translation. An iterator of `memchr_iter` walked in any other way stays a gap |
| rustix's `Dir` (its reader of folders) and `readlinkat` | the calls that go below a list are written by hand (`call_rustix`): `getdents`, `_readlinkat` and `stat` with its kin are the runtime's (`Stat` is read field by field from the kernel's words), a short path goes the way of a long one (`with_c_str` fills a `MaybeUninit`), and in the module of `Dir` alone `capacity` answers a size of the runtime's own, which only says how much one call reads, and the address of a local's field is its offset, as only distances are asked. `RawDir` is a gap |
| `size_of`, `align_of` | the number Rust gives, where `repr` or the language fixes it, or where the rules by which rustc lays out a type leave one answer (`measured`): structs, enums with a tag or in the spare values of a field, boxes. An enum whose smaller variants may or may not fit beside such a field stays a gap. A function that works out from another `size_of` only how much room to ask for, as serde's `size_hint::cautious`, is not called where its answer goes into `with_capacity` or `reserve` alone (`no_room`): what room a list has cannot be asked |
| `asm!` | a C function of GNU extended `asm` per block; the translator picks the registers and writes their names into the template; blocks naming `rsp` or `rbp` are gaps. The address of a local number or field (`in(reg) &mut x87`) is that of a list of one the block is given, read back where it may write |
| `global_asm!`, naked functions | generated `.S`; a naked function is called like a foreign one, and calls into the assembly pass the Rust functions it names, so Blood keeps them |
| raw pointers across the C boundary | the address, as `u64` |
| x86 vector types and intrinsics | `rt.V128` and `rt.V256`; each intrinsic is a C function that runs the real one, built for its feature |
| `__cpuid`, `__cpuid_count` | a C function that asks the processor, as `_xgetbv` is one |
| `extern` blocks, C-ABI calls, variadics | a generated C shim per callee, named for its symbol in C, declared in the `bc_native` service, which is `shareable` so that a thread may call C: that the function takes it is the claim the Rust program makes with its `unsafe`. A function declared by a block inside a body, which rustdoc does not list, takes its arguments and answer from the calls, and its ABI, `...`, `#[link_name]` and `#[link(name)]` from the source of the function around it |
| an array of numbers, pointers or `Wrapping` numbers given to C by reference, `f(&mut words)` | a list of its elements that C is given the address of; of a `&mut` the elements are read back after the call (`array_given`, `written_back`) |
| a `static` of an `extern` block | its address, asked by a C function under the name it has in C: read and written there, and as an atomic where its type is one (`static_of_c`). One in a body whose name a macro gives is a gap |
| a pointer into a list that a C function answers, `SHA256(msg.as_ptr(), n, out.as_mut_ptr());` | asked at the call where it is thrown away or only compared with null (`pointer_unread`); where it is kept the list has to stay, or it is a gap |
| C function pointer | its address, `u64`; calls through it go to a C shim |
| a C function given as a value to a function of the program, `through(state, blocks, sha256_block)` | a Blood function that calls it, with the pointers to arrays as addresses; the block of the body that declares it is read for its types; where a macro elsewhere declares it, `fn $f(..)`, the types are those of the pointer and the name in C has the prefix that all C functions of the crate have (`symbol_prefix`), and without one it is a gap. What a method answers that only gives the address of the slice in a field, `blocks.as_ptr()`, is that address asked at the call (`address_answered`) |
| C function pointer to a Rust function | C definition in front of an `@c_fn`, which Blood keeps only while something names it |
| a function C calls that reaches what `Globals`, `Cells` or `Sites` holds, or channels, threads or rings | `main` puts the state of each such service in a `std.hot` shared box and gives C the number, which the C definition passes on; the `@c_fn` provides the layer on it, so it sees the program's values on any thread. One that runs while `main` has not filled the box, or after it, stops the program. A library without a `main` publishes nothing |
| `Box::into_raw` of a boxed closure, `&*p` and `drop(Box::from_raw(p))` of that pointer | the `dyn Fn` enum in a slot, the pointer the address of its cell, as a struct behind a handle; reading through it copies the closure, so a call may end the box it was reached by; what the closure owns ends at `from_raw` |
| `if let Some(p) = v.as_x_mut()`, where the method only answers what one variant of `v` holds | the `if let` of that variant on `v` itself, so what is written through `p` is stored back. The method, which answers a `&mut`, stays a gap for any other use |
| a `bool` constant of a trait declared in a function, whose initialiser asserts its own value | `true`: rustc has evaluated it wherever it is used |
| a constant of a trait whose type an argument of the trait gives, as `const VALUE: T` of `MultipleOf<Other, T>` | at a use whose types are all known, the number or text the one impl for them says; a function that uses it for its own parameters is copied per type. Where an impl over a parameter may be meant, a gap (`open_const`) |
| a match guard with a loop or a closure in it | a function made of the guard, called where it stands; one that changes what it reads is a gap |
| a map or set looked up by the list its struct keys lend (`Borrow<[T]>`) | asked by a key made of a copy of that list |
| a function that answers `impl AsRef<..>` | answers the type its body has, and each call of it is read so, also where it is given on to an `impl AsRef<..>` parameter (`Program.name_responses`); a type that names a parameter of the function stays hidden |
| `Option` of a pair of lent parts, taken apart by a pattern | the lent text in it may be a copy, as it is only read |
| a `fn` type that names a struct with a field of that very type, as clap's `Command` holds `fn(Command) -> Command` | a number, and a function per type that calls what it stands for, as for a pointer a store keeps (`emit/fnptr.blood`): a value that holds a `fn` value leaves no `&mut` in Blood, so it could not be taken or swapped |
| a function pointer that changes an argument and answers a part of another in a tuple, `fn(&mut State, &[u8]) -> (usize, &[u8])` | a number, called through a `match` over the functions it may be (`hands_back_the_rest`): a `fn` value of Blood lends nothing it answers beside other values |
| a pointer type kept in a shared cell or a store (`static HOOKS: Mutex<Vec<fn(&mut T)>>`), in a static, or in any type the enum of a kept `dyn` has a variant for, made one here or not (`tracing`'s subscriber with its `make_writer`) | a number, also where no function of the program is ever named for it: Blood keeps no `fn` value in shared state (`World.dyn_pointers`). A generic struct a store keeps whose pointer names its parameter (`Event<S>(fn(&mut S))`) is copied per type, as such a pointer is a number for each |
| `Option<(&str, &S)>` or `(.., &S)` answered from a field of a `match` or closure binding, as clap's `ArgMatches::subcommand` | every borrowed part is a copy and so is the answer's type, since Blood lends no field of a binding inside a pair; a struct with cells or a function value is left borrowed, and Blood refuses it |
| `let pair = if let Some(a) = get() { Some((name, a)) } else { chain.next() }`, where `chain` is a held chain with closures, as clap's `parse_long_arg` | the object of the chain hands out structs of its own, so the pairs written beside it hold copies too and the `let` says so (`owns_stepped_pair`). Only where every other branch is a pair written out or `None`; nothing is written through a `&` |
| a function that answers `Option<&S>` with what `next`, `find`, `last` or `nth` finds through `flatten` or `flat_map`, as clap's `MatchedArg::first` | `Option<S>`, the found element copied: a local of the loop lends it, and Blood lets no view outlive that |
| a function that answers `Option<&V>` with what a search through a `BTreeMap` finds | `Option<V>`, a copy, as in the row above (`World.answers_found_in_tree`) |
| `flatten` over an `Option<&Vec<T>>`, as `map.get(k).into_iter().flatten()` | the list itself is walked, or an empty one for `None` |
| `let it = a.iter().map(f).chain(b)` over what locals hold, named once after, in a function that writes nothing | the chain stands where it is walked, whose closures run there in Rust too (`walked_in_place`) |
| C function pointer to a copy made for const values | named for the function and the values; the copy is exported once made |
| `repr(transparent)` struct, `Option` of a C function pointer at the boundary | what it holds, `None` as null; both `transmute` to and from an address |
| enum without fields with an integer or C `repr`, between Rust and C, callbacks too | that integer; a value from C that no variant has panics |
| `repr(C)` struct or union of one integer or pointer, passed by value | what it holds |
| a field of a `repr(C)` struct that is a `repr(transparent)` wrapper of `MaybeUninit<T>`, as `libc`'s padding | a `T`: the same layout, and only zero or what C wrote is in it |
| `x as *mut S` of a reference, passed to C, where `S` is a `repr(C)` or `transparent` struct of plain values that C can lay out, `Copy` or not, without a `Drop`; an `align(N)` of at most 8 may stand where it adds nothing to the size | `S` itself, `mut` where the reference is unique, so C is given its address; such structs are written `@repr(C)`, without their `PhantomData` fields. An `Option` of a C function in such a struct without raw pointers, as `sa_restorer`, is held as its address, 0 for `None`: it is zeroed, written and read as the `Option` it is in Rust; `&mut` of it and a pattern on it are gaps |
| `&raw mut x` of a local C has no layout for, a struct of Rust's own, a `Vec`, a `String`, given as the `void *` context to a C function that calls back before it returns (`dl_iterate_phdr`, `qsort_r`, `mi_stats_print_out`, `mi_heap_visit_blocks`, `_Unwind_Backtrace`), or to any C function where nothing after the call could still lead C to `x` (`last_led`) | the local moves into a slot for the call, C is given the slot's number plus 1, and the one `&mut *data.cast::<T>()` of the callback borrows the slot (`World.lower_contexts`). Gaps: any other C function, which may keep the pointer, a value that holds a reference or a closure, two dereferences in one callback |
| an `extern "C" fn call<F: FnOnce() -> u32>` whose only type parameters are closures, given as `call::<F>` | C has one address for it, so it is one function with no type parameters, its body read with `F` as the `dyn Fn` enum of that signature (`erased_generics`). `call::<F>` names it where `F` is that enum there too, as for a closure its function stores (`Some(f)`); with any other type it is a gap. `f.take()` of the `Option<F>` behind the context puts `None` in the slot and holds nothing while the closure runs (`taken_at_once`), so assembly may leave the frames of the callback for good, as `ExitThread` does. What those frames own is then not dropped, as in Rust |
| an `extern "C" fn release<T: Kind>`, given as `release::<Song>` by its address, in a table of a static or called | one function for each type, `release_Song`, named with its types (`is_typed_export`); two with the same types are one |
| `&*ptr::from_ref(&x)` | `x`: the borrow is only made anew. A `&'static AtomicX` held as its address gives that address to `ptr::eq`; a list whose address is put in a local C struct that is only lent to C calls may be a parameter or captured by a closure |
| `ptr::eq(a, b)` of references to structs, and `r as *const S as usize` of one such | `S` carries a number, `number_`: each value built gets the next one, a static a constant one, and what a holder of the reference has keeps it. It is the address wherever one is asked for and leads to no memory. Only for a struct without type parameters or `repr`, which derives no `Clone`, comparison, `Hash` or `Default`, and where no body reads through a pointer to one, casts a number back to one, reckons with its address, writes one over whole, lends one written on the spot or builds one in a `const fn` (`emit/passed_on.blood`); else a gap |
| `&*(at as *const S)`, a `*const S` out of an `AtomicPtr`, and an `extern` function's parameter `&'static S`, where `S` carries a number | the value `Globals` notes under that number when its address is asked for: a copy, which reaches the same cells and slots (`Program.scan_recalled`). `&S` is the value everywhere, so `Box::leak` of one is what it is given. Only for an `S` without `Clone` or `Drop` whose plain fields nothing writes through a reference; an address nothing was noted under ends the program. `from_raw_parts` of an array of such addresses, as a `&[&S]`, is a list of what each names |
| a static `[AtomicPtr<T>; N]` | the addresses, in C storage as other atomics |
| `&raw` of a parameter taken by value, and of a number lent as `v: &T` whose address only goes to C | a local bound to it first thing, which has memory; C is shown the copy. A generic function that asks the size of `T` and the address of a `T` is copied per type (`measured_params`) |
| a parameter `of: &u8`, or of another number, that is only asked where it is, as `fn handle(of: &'static u8) -> *const u8` | a pointer, and whoever calls gives `&raw` of what it lends (`World.only_places`); a number has no address of its own here |
| `let r: &mut S = Box::leak(b)`, `S` a struct C can lay out, that points into itself or whose address is kept | memory of its own that is never freed, as `Box::into_raw`; `r` and references to `S` or to such a struct in it are addresses in that body (`World.lower_leaked`). Only where the body takes, answers and gives on no reference to one, else as before |
| `Box::into_raw(b)`, `Box::from_raw(p)` of such an `S` used through its pointer | `S` is moved to memory of its own; `from_raw` reads it out and frees that memory |
| `(*p).arr[a..b].copy_from_slice(..)`, `.fill(..)` of an array of numbers or pointers in such memory | the slice that `from_raw_parts_mut` makes of its address, written in place (`cut_arrays`); any other `&mut` of a part of it is a gap |
| `r as *mut S as u64` or `*mut S` of a parameter `r: &mut S`, `S` laid out as C does, given to a function of the program | the address of the caller's own struct, where every use of it ends with the call: read, compared, given to C or to functions that do no more with it, in a local, an array, a struct or a closure of an iterator call on the way (`World.stays_inside`). One that is answered, assigned or given to anything else is a gap. A local kept in memory whose address a closure of an iterator call takes gives its own |
| `if let Some(ref mut m) = local { info.p_next = ptr::from_mut(m).cast() }`, `m` a `Copy` struct C can lay out, and nothing else uses the `Option` | the struct is copied to a local of its own beside the `Option`, and `m` names that. `code.map(|c| Info::default().code(c))`, a closure of calls alone that captures nothing, is the `match` it stands for, where the struct keeps an address |
| `IoSlice` | the bytes it borrows, as a `Vec<u8>` of its own |
| `fn` declared in a function | an item of the module, its C signature read off its body |
| struct declared in a body (a function's or a method's) or `const _`, as `bitflags!` writes | a tuple struct of the module: fields read off what builds and reads it, methods off their bodies, their trait (operators, `Extend` and `FromIterator` of itself, `IntoIterator` too) off the `impl` line. Two such structs of one name in blocks of one function that the dump does not number apart (`tools/names-apart`) are a gap: rustc prints both alike, so no body says which it means. A closure’s are told apart by the closure. The others are seen by two `impl`s of one trait, or two inherent methods of one name, that the function gives the name, or by its text, outside closures, declaring it twice. One with type parameters, as serde's `VecVisitor<T>`, takes its fields from a literal that builds it with a distinct parameter for each; an enum with parameters, or a struct no literal so builds, stays unknown. An `impl` of a trait on it that no JSON lists, as of a dependency, takes the struct's parameters where the block binds an associated type to each, as `type Error = E`, with the bounds the trait puts on that type; otherwise none, and it is a gap |
| `fmt::Arguments` as a value | `rt.Arguments`, holding the text made where `format_args!` is: the formatting impls are pure, so when they run cannot be told |
| `std::ffi::c_int` and kin | the x86-64 Linux integer |
| a union of integers, floats and thin pointers | a struct of its bits; reading and writing a field takes its bytes of them |
| a union with a C struct or an array among its fields, as `XEvent`, or with a union within those, as `siginfo_t` has | a struct of its words, and its size and alignment are those C gives it: a struct that holds one is given to C only where the words come to that size; a field is read and written at its C offsets, as a copy, and a write through a field (`u.key.x = 1`, `as_mut`) is a reported gap |
| a list or a local lent to a C struct and given away once the struct is done with (returned, or put into a guard) | lent as it lies: Rust ends the borrow before the move, and Blood frees nothing that is still to be moved. The move must come on every way on from there, and no way out in between may read the struct; the function that lends must say so by a lifetime |
| a value lent to a C struct that no local holds (what a pattern binds, `from_ref` of a field, a range), shared and of numbers, pointers or C structs that copy | a copy in a list the function holds to its end, where neither its answer nor a `&mut` parameter can hold the struct (`emit/prefix.blood`); a struct lies in a list of its own there, so that it stays where it is as more are lent. A closure that an iterator or an `Option` runs there and then lends to the end of the function around it (`held_until`): Rust does not let the value change while the struct lives |
| a function that only prefetches (`_mm_prefetch`) | left out where it is called, with the local that held its address: a hint changes nothing a program can see |
| any other union without type parameters, as `memchr`'s `SearcherKind` | an enum with a variant for each field; writing a field makes that variant, reading the one written answers it, and reading another panics, naming both. A union with a field that is read and never written is meant to be reinterpreted, and stays a reported gap |
| immutable `static` | `const` |
| an associated type bound to `Option<&T>` whose method reads a `dyn Any` (`Program.own_read_answers`) | bound to `Option<T>`: what is read there is a copy, which no one lends |
| `take` and `mem::replace` of a value that keeps a reference (`World.keeps_lent`) | copied out before the new one is put there, as `mem.replace` stores no view; where it keeps a `&mut` or something owned beside it, a gap: a copy would lose writes, and Blood lets no such value be written over |
| `match r { Ok(x) => x }`, `let Ok(x) = r;` of a `Result` whose other side has no value (`Infallible`) | an arm or an `else` that panics (`without_value`), which Blood asks for |
| `fn make(input: I, kind: Kind) -> Self`, `fn take(&self, n: usize) -> Self` of a trait that `&[u8]` implements too, as nom has them | the row names what is given by value (`World.given_up`); `take` takes `self` by value and a call gives it a copy, which of a slice copies nothing (`World.gives_part`). A slice handed by value to a generic function whose answer keeps it is refused by Blood |
| a `const` made by a call of a `const fn` that reads or writes memory in Blood (`transmute`, `to_le_bytes`), of this crate or another (`Program.note_run_consts`) | a function without parameters: Blood does neither while it compiles |
| a `const` or `static` of a slice type whose array is not written out, as `"Alnum".as_bytes()` or another static holding it | a function that answers an owned list, sliced where it is read, since Blood keeps no borrowed slice in a constant |
| a byte string with a byte that is no text, or `&[]`, that the answer lends, `Ends::from_parts(b"\x8f", 3)`, or that is the answer beside a list `self` lends, `_ => &[]` | a view of the bytes, which lie in C as Rust has them in the program (`World.lasting_bytes`), and `rt.no_items`; Blood keeps only `b"ab"` for good and builds the others where they stand. A constant that puts them in a struct is a function (`World.makes_lasting`) |
| `fn from_raw(raw: Self::Raw) -> Self`, where the trait asks `Raw` to be `Copy` | the row lends it (`World.self_lent`): only read, nobody can miss it, and Blood takes no copy of a lent item of a type parameter for a value to give away. What such a method is given by value itself, `self.0.to_raw()`, is given on as a copy (`World.owned_place`) |
| a struct that somewhere lends a `static` only a function makes in Blood, `Borrowed { map: T::SINGLETON }` | the field holds the value, and what a caller lends is cloned into it (`Program.hold_made_statics`). Known cost: that clone, small where the data itself is lent. Not for a type with a cell, a lock or an atomic |
| `PointName::from_der(&mut Reader::new(input))`, whose answer keeps bytes that the reader was made over | `PointName.from_der(mut Reader.new(input))` (`World.lent_unnamed`): given a name, the reader would lend the answer to Blood, which ends with the function |
| `match open(m) { Ok(plain) => .., Err(Decrypt) if self.trial() => .., Err(e) => Err(e) }`, written as an `if` chain, where the first arm answers lent bytes | `if key is .Ok(_) { let .Ok(plain) = move key else ..` (`World.arm_moved`): what the test binds is a view of `key` to Blood, also once copied |
| `locator(self)` of a struct of nothing but lent bytes, after `slice(&self)` lent some of them | the call is given a copy, which is the same view (`World.lent_before`) |
| `fn hash(&self) -> &'static dyn Hash { self.common().hash }`, where `common` answers the value | the value (`World.part_of_answered`) |
| a struct that keeps as a reference what a call answers a copy of (`answers_copy`), as webpki's `VerifiedPath` its anchor | its references are values (`Program.hold_answered_copies`). Known cost: one copy of each for every such struct. Not where the address is compared |
| `match <[_; 1]>::try_from(items) { Ok([item]) => item, Err(items) => .. }` and `items.into_iter().map(Item::into_owned).collect()` over items that hold views | the match takes the whole (`match move`), the one item goes out as a copy of what it shows, and a list's own item is moved on in each turn (`World.moved_on`): Blood lets no other copy of such a struct out |
| `match self.inner.read() { Ok(Some(_)) => self.inner.take(), .. }`, whose call by `&mut` lends what no arm names (`World.lower_told_only`) | only how the call went is matched, `told: Result<Option<()>, E>`: Blood holds the loan until the match ends, Rust until its last use. A `match` that answers the whole payload as a view leaves it where it lies. An error that an arm answers is copied, which Blood asks for, and what such a call shows is read where it lies |
| `Shown { encoder: Encoder::new(engine) }` of a `&E`, a struct that keeps a view inside another one, and `Walk::new(self.data.deref())` of a struct | the parameter is `engine: view E`, as where the struct keeps it itself (`World.keeps_param`) |
| a match whose arms each answer what they bind of a generic struct; `slot.assume_init_ref()` as the answer | `rt.lent_view(writer)`; `rt.lent_inside(this.value)`. |
| `self.engine.config()` where the field is a `&E` | `Engine.config<E>(this.engine)`: told what `Self` is, Blood takes the view, and nothing is copied |
| `impl<T, F> Copy for Parts<'_, T, F> {}`, which asks nothing of its parameters | copied whatever they are, also over `str` |
| a `&'static` list in a field of a struct | a `Vec` of its own |
| a `&[u8]` in an enum without a lifetime that another enum has in a variant, as xmlparser's `StreamError` in its `Error` (`Program.hold_cloned_bytes`) | a `Vec` of its own: the bytes are there for good and few. One with a lifetime keeps its view, as it may lend any part of what is read |
| an item that `find` or `Option::filter` of borrowed items keeps, of a type whose `&T` is written as the value; `find(..).cloned()` | a copy of the item, made once it is found |
| a loop over a `&Vec` or `&[T; N]` that a function or a map lends | over its slice, named first: Blood neither walks nor measures the lent list itself |
| a `&'static [T]` of copied items that a function takes out of a constant table, plain or in `Some`, `Ok` or both | a `Vec` of its own (`World.owns_table`). Known cost: every call copies the list it answers, never the table around it |
| a table row that holds slices, `(&str, &[T])` in a constant list | a tuple with a `Vec` in place of each slice (`World.table_row`): Blood keeps no slice inside a constant |
| a constant of a trait that takes a number, `<Tiny<2> as Niche<2>>::PATTERN` | its value where it is read, with the number put in (`World.numbered_const`): Blood has no such trait, and one with nothing but constants is not written. A read through a type parameter is a gap |
| `Ok(0) => a, Err(e) => Err(f(e)), Ok(n) => c` on a value made for the `match` | `.Err(e) => .Err(f(e)), .Ok(n) => if n is 0 { a } else { c }` (`World.numbers_apart`): Blood lends what a `match` takes where two arms name one variant, and the error could not be kept |
| a slice of what a `match` arm binds, answered by the function | the payload bound again as an `Option<view P>` and asked for by `rt.lent_part` (`World.lent_to_all`): Blood lends an arm's binding to that arm alone. `self.x.as_ref().unwrap()` and `self.x.as_ref()?` in a function that answers a reference are `rt.lent_inside` likewise |
| `Some(self.values.lm_get(i).unwrap().1)`, a side of a pair that a call lends, answered in an `Option` (`World.lent_side`) | `match` of the call, `.Some((_, side)) => side`, with the panic of `unwrap` in the other arm: what `rt.unwrap` gives lends nothing on |
| `place.as_ref().map(Result::as_ref)` answered, an `Option<Result<&O, &E>>` | the copy, and the head says `Option<Result<O, E>>`: Blood lends nothing from within two enums. A gap where a side changes through `&` |
| a `&'static dyn` in a variant of an enum, where no implementer keeps a `Cell` or an atomic in place, as `tracing`'s `Kind::Global` | the value itself, even where an implementer has a `Drop`: it is never dropped |
| statics that name each other in a circle | functions that make them; a field that leads round holds a tag that names the static (an enum for each such type), and reading it makes the value. A tag is data, so `clone` of what holds one borrows nothing, where Blood counts a function value as a borrow |
| `clone` of what a call answers a reference to, where the caller keeps the copy | `.to_owned()` of the view a generated `lent_*` function lends: Blood's `clone` of such a view is a view. Not for a type with type parameters |
| a reference a function answers with, to a part of what a call answers (`&self.bucket().key`), or to what `next().map(f)` makes of a list's element | the call is named first, since Blood lets a view leave only from a place with a name; the list lends the element where it lies (`next_lent`). `into_*(self)` of a struct that holds a `&mut` stays a gap |
| a `&'static` in a struct to a `repr(C)` struct of pointers, as `wl_interface` | the number of the C table; reading it gives the raw pointer |
| a `static` of a struct with atomics, as counters and `tracing`'s callsites are, or a `static` that holds atomics or locks in arrays, tuples or structs | a field of the `Sites` layer; see Statics with atomics |
| a `static` that is a lock or `Condvar`, or an array or struct of them and of what never changes | held by `Globals`: a reference to it, or to an element, is a copy, which names the same slots |
| `static mut` and atomic statics of integers and `bool`, arrays of them and arrays of arrays (held row after row, each index checked against its own length), `thread_local!` `Cell`s of them and arrays of `Cell`s (used by index; walking an array of atomics counts through it as below, walking one of `Cell`s is a gap) | C storage in `statics.c`, reached through one `extern service Statics`, so their users declare `needs`; initial values are worked out in the translator; values cross, references do not; `if let Some(x) = ARRAY.get(i)` names the element by its index as a walk does, and the length of such an array is the number; a part `ARRAY[a..b]` and a row of an array of arrays are walked from the first element to the end, the bounds checked first; only `&raw` of a whole atomic static, or of a list of them, is its address there |
| `read_volatile`, `write_volatile` of an integer, a `bool` or a raw pointer | the plain access beside a call into C that the compiler cannot see through; of an integer the function holds itself, as subtle hides a choice from the compiler with, `n.black_box()`; of a struct or array, a gap |
| `core::arch::x86_64::cmpxchg16b` | `rt.cmpxchg16b`, the instruction in `memory.c`; always sequentially consistent |
| a `thread_local!` `UnsafeCell` of an array of integers, reached by `get` in `with` | a `_Thread_local` array in `statics.c`; `get` answers its address, which holds for the thread's life, as in Rust |
| an `UnsafeCell` of a number, a `bool` or a pointer | the address of memory of its own (`own_cell`), which `get` answers, `new` and a conversion make and `into_inner` frees. One in a struct that ends is not freed. In a `repr(C)` struct, where C finds the value in its place, it is a gap, and `size_of` of what holds one has no answer |
| a `static mut` of a struct or enum of the program without a `repr` or a raw pointer in it | held by `Globals`: a read is a copy, which no one can tell, since Rust forbids writing it while a reference to it lives, and `STATIC = value` replaces it, ending the old value. Writing only a part of it is a gap |
| a `static mut` of a `&'static dyn`, as `log`'s `LOGGER`, where no implementer keeps a `Cell` or an atomic in place | held by `Globals` as the value itself, as in a variant above. `Box::leak` of such a `dyn`, only read through, is the value it is given; of one with drop work it is a gap |
| `&*Arc::into_raw(a)`, `Rc` alike, where the `Arc` is not counted | the value itself, which is never dropped |
| the same where the `Arc` is counted and what it holds does not change | a copy of what its slot holds; the count is never given back, so the slot stays |
| `as_ref` of an `Arc` or `Rc` | as `deref`; a `&dyn` answered from a counted slot is a copy, which no one can tell since what is counted does not change |
| `Some(&self.0)` answered as an `Option<&dyn Trait>` | the enum is made there, so the function answers it and not a view (`makes_dyns`) |
| a static C reads by address (pointers, integers, arrays, `repr(C)` structs) that is mutable or points in a cycle | C data in `statics.c`; Rust code gets its address and nothing else |
| an immutable static that holds addresses of functions of the program as raw pointers (a table of methods, `Vtbl<N>([f as *const (), ..])`, or a `repr(C)` struct of typed function fields; a `&str` beside them lies there as its address and length, and is read back through a raw pointer) | C data in `statics.c` too, whose functions are exported and kept by whoever takes the address. An initialiser that is not written out, as one a `while` loop and `const fn`s fill, is run through by the translator (`emit/table_run.blood`): `let`, assignment to a local or its element, `while`, `const fn`, unsigned arithmetic refused where Rust's would overflow, at most 3000000 steps (each use of a constant runs it again); anything else is a gap that names the construct. A static with atomics is such C data only where it points at a table, as a COM object does, and is then never a `Sites` static. A field or element read by name is read where C holds it . A constant that keeps a reference to such a static, as a list of the objects handed out does, holds its address, so it is a function, run at each use as Rust evaluates a constant there; a list of lists in one owns its inner lists. A `&'static` field of a `repr(C)` struct that refers to a table of method addresses (`Table<N>([*const (); N])`) is a raw pointer too, and so is every `&'static` to a table type that an immutable static has, as the parameter of a constructor. The run follows constants and tuples, field reads, `&&` and `||`, and `if let Some(x)` of an `Option` that is no address |
| a static or constant whose struct has an `fn` in a field (rustls' key exchange groups) | the function that makes it: Blood keeps no function value in a constant. What the `fn` takes does not count as held by the static, so one that takes a `Cell` is no static that changes. A `static mut` of one is a gap |
| a type's own inherent `to_owned` or `clone` | a function named apart: a call by that name reaches the one Blood has on every value |
| a constant `&[&[u8]]` given where a list of slices is asked for | the slices of its items, listed by `rt.slices_of`: a constant keeps lists, no views |
| a constant `&[u8]` in a function whose answer keeps a reference (`KeyUsage::server_auth()`) | its value written out: a view of a named constant is taken for the function's own |
| a generic default method that a blanket gives a type; a generic function that answers a holder of a `&M` (`Option<Held<&M>>`) given a struct whose reference is written as the value | a copy per call |
| a number or a thin raw pointer behind a `&mut` handed straight to C (a `&mut` parameter, a local, a struct field) | Blood hands C a copy of a scalar, so C is given a list of one, read back into the place once it returns; a gap where the pointer's type, or a length beside bytes or `void`, shows C is given more than the one value |
| `&raw const *r`, or `r` given where a raw pointer is taken, of a reference `r` bound once to `&*p`, `p` a pointer binding never assigned | `p` itself; a parameter `p` that a later binding of its name hides gets the name `p_address` |
| `as_ptr` of numbers or pointers nothing ever writes: a constant, an immutable `static`, or what a `&'static` parameter leads to; and the address of one row of such a list of arrays of numbers (`&IIDS[1]`) | the address of a permanent copy in C memory, one for each content. Where the list comes by a parameter or a call and its address is made a number (but to see its alignment) or compared, it is a gap: two statics of the same content have one copy there (`told_apart`) |
| `as_ptr`, `as_mut_ptr` of a list that is then forgotten, or of a `Box::leak` used for nothing else, outside a loop; or of `v.leak()` and `Box::leak(..)` where they are called | the address of a copy in C memory that is never freed |
| `Box::leak(v.into_boxed_slice())` that is at once a `&[T]` of numbers or pointers | the list itself: each holder has a copy, and `as_ptr` of a `&'static` one is the address of a lasting copy, one for each content |
| `Read` and `Write` of `&TcpStream`, `&UnixStream` and `&File` | done on the descriptor alone, by the functions for a file: what is lent cannot be a `mut` argument, and the number says all |
| `Box::leak(s.into_boxed_str())`, `String::leak` | the string itself: a `&'static str` is an owned `str` where it is kept, so each holder has a copy of the bytes, which nothing changes |
| `Box::leak(Box::new(v))` seen as a `&'static`, where the struct has only atomics, locks and plain values, is no generic, derives or implements no `Clone` or `Drop`, and references to it are kept (inside the type of a static, in a field for good, or answered as a `&'static` or an `Option` of one) | the value: every copy reaches the same cells and slots, so `&T` of it is the struct itself wherever it is kept (`Program.hold_leaked`). Nothing ends it. Its address is that of its first atomic's cell; the address of one of locks alone, one that owns a list or text, and a leaked value used as `&mut` are gaps |
| `&s.lock as *const _ as usize`, `MutexGuard::mutex(&guard) as *const _ as usize` of `parking_lot` or std, made a number at once | the number of the lock's slot, as `Arc::as_ptr` has it: one for the lock and for each guard of it, and never 0 (`number_locks`). No memory lies there; a pointer to a lock that is kept as a pointer is a gap |
| `arr.as_ptr()` of `u8` or `i8` handed to `CStr::from_ptr`, directly or through a function that does nothing else with it | the address of a permanent copy of the bytes before the first NUL, one for each content: `from_ptr` reads no further and copies (`rt.text_of_u8`, `text_of_i8`) |
| `X.as_ptr()` of a constant, a literal or a `static` that is not `static mut`, of numbers | the address of a copy in C memory that lives for ever, one for each static and content |
| `a.as_ptr() as usize - b.as_ptr() as usize`, two local lists of numbers, as x11rb finds how far it has parsed | C is given both lists in one call and subtracts the addresses; where `a` does not lie in `b` (one of them is a copy) the program stops |
| `ptr::copy_nonoverlapping` (and `copy_to_`, `copy_from_`) with `list.as_ptr()` or `as_mut_ptr()`, perhaps `.add(n)`, on a side, the elements integers or floats; from a list to memory also structs, and `copy`, `copy_to`, `copy_from` | a loop over the elements of the list itself and the memory on the other side; no address of the list is taken, so nothing has to outlive it. What allows an overlap reads the part of the list first. In a function over `T` that copies so, it is copied per type |
| `&a[k]` or `&mut a[k]` made a raw pointer, of a list or array | the address of that element in the list itself, from which C may go on to the next ones; no copy |
| `&mut *<*mut _>::cast::<Base>(x)`, where `x` is `self` or what a `&mut` local refers to, and its struct begins with the fields of `Base`, both `repr(C)` | the local is `x` itself: `base.field` is `x.field`, and `base` made a pointer is the address of `x` |
| a reference made from a raw pointer only to reach fields, `(&*p).refs` or `let fence = &*p.cast::<Fence>()` | the fields of `*p`, read and written where they are; one passed on whole stays a gap. A `let x = &mut *p`, alone or one of a tuple of them, whose `x` only reaches fields, or reads or replaces the whole, is the pointer `p` itself, whatever `p` is. `&mut *p`, or of a part of it, handed to a function of the program is a copy passed as `mut` and written back when it returns, since Rust lets nothing else reach the place meanwhile; a gap where the function never returns or the value is not read and written whole |
| `*(&n as *const u64 as *const [u8; 8])`, `*(p as *const f32 as *const u32)`: a number of at most 64 bits read through a pointer as another number or as bytes of the same size, as `byteorder` does | the bits of the value, little-endian, as `transmute` gives them; only where it is read, so a write through such a pointer stays a gap |
| a struct that is boxed and made raw (`Box::into_raw(Box::new(T { .. }))`) | its address in C memory, the one representation of `&T`, `&mut T` and pointers to it in the whole program (`emit/resident.blood`); a raw pointer to it may be what a std function that only hands it on is given (`then_some`, `mem::replace`); see "Structs at their C address" |
| `Box::from_raw(slice_from_raw_parts_mut(p, n))` of structs of numbers, pointers and atomics | `rt.Block`: address, length and stride (`block_address`), in the whole program for `Box<[S]>`, `&[S]` and `[S]`; `S` lies at its address, in Rust's layout for `repr(C)`, else in ours, which `Layout::array::<S>` answers for too. An item is its address, a part is a block, and only what goes over one makes the list of addresses. Only where a `static` that is not `mut` keeps each such box, in a `OnceLock` that `get_or_init` fills (`block_let_go`): it is never dropped or grown, so the memory stays as long as every handle. A box kept, dropped or handed on anywhere else, a `LazyLock` too, is a gap, as is an `S` with a `Drop`, a lock or a list |
| the same of a struct without a C layout that is made elsewhere, as `give<T>(value: T)` does | a handle too, where every use of a value of it only moves it, also through `Option`, `Result` and `?`: one borrowed, read by a field or taken apart where it is owned is still a gap |
| `Box::into_raw` / `Box::from_raw` of another struct or enum, without a C layout or not made raw where it is boxed, one declared in a function without a `repr`, or a `Result`, whose pointer C takes as `void *` or an integer | the value in a slot, the pointer the address of a cell that names it; `from_raw` takes it out once, from any thread, and panics on a second time or a pointer that is not of one. `&*p`, `(*p).field` and `p.as_ref()` of a struct with no parameters, whose fields nothing changes in place but cells (atomics, locks, `Arc`), are a copy out of the slot that shares those cells. Any other use through the pointer anywhere (a write, `&mut`, a cast to another type, C given it as a pointer to the type, the address of a `&T` of it) is a gap at both calls, which name the place |
| `let new = Box::new(S { .. });`, read through (`&*new.status`) and then made raw by one `Box::into_raw(new)` that runs whenever its block does | made raw where it is made, and read through the pointer (`raw_early`) |
| `p.as_ref()`, `p.as_mut()` of a pointer to a struct at its C address, in a function generic over it too | that address in an `Option`, `None` for a null one |
| `static X: LazyLock<&'static S> = LazyLock::new(..)`, `S` a struct at its C address | the address, made on first use and kept by `Globals`; `&X.field` is an address in it |
| `if a && let Some(x) = lock.as_mut() { y } else { n }`, a guard taken by the chain | nested `if`s without an `else`, which note that they ran or hold what they answer; `n` runs after them, so the guard has ended there (`part_chain`). One whose answer lends something is a gap |
| `Box::into_raw` / `Box::from_raw` of a number, a `bool` or a pointer | memory of its own that holds it; `from_raw` reads it out and frees that memory |
| `handle.as_ref()` on a pointer to such a struct, also in a generic function as `get<T>`, which is then written per type | the pointer itself, or `None` for a null one: what is read through the answer is read from the slot the handle names, so a second handle sees it |
| a `repr(C, align(16))` `Copy` struct that raw pointers lead to, as `CONTEXT` | `&T` and `&mut T` of it are `rt.Ptr` in the whole program, and a borrowed local is a C block aligned as Rust says; the value stays the plain record, written `@repr(C)` with what it holds (`emit/memory.blood`) |
| `*const Header`, where structs that begin with `Header` (its fields, or one of it), all `repr(C)`, are cast back from it: a table of handlers of many kinds (`emit/given.blood`) | `Header` itself, held by value, with the whole it began (`Header_Whole`, an enum of those structs). `Box::into_raw(Box::new(whole)) as *const Header` copies the leading fields and keeps the whole; `&*(p as *const Whole)` reads it where it is, and panics where it is another kind. Not where one of them is kept at its address: the casts are the memory's there |
| `num::Wrapping` of an integer | `rt.Wrapping`, its operators written out on the number it holds |
| `mem::ManuallyDrop<T>` | `rt.ManuallyDrop`, a struct with the value in it, which no code that ends values looks into (`World.open_manual_drops`): `new`, `into_inner` and what goes through a `deref` are the making and the field. Its `drop` and `take` end or answer a copy: no one may use the original again |
| `&raw` of an immutable `static` that nothing can change, as one that only serves as an identity | a second copy of its value in C (the initialiser run through where it calls `const fn`s), whose address every `&raw` of the static answers; reads are still the `const`, which the copy equals |
| `OnceLock`, `OnceCell`, in a value or a `static`, and `once_cell::sync::OnceCell`, which stands for the same type (`stand_filled_once`; of its methods those std has too, the others are gaps) | a slot of the slab that starts empty; `get_or_init` claims the empty slot and runs the initialiser outside the lock, and the others wait; `LazyLock` statics claim theirs the same way. `tokio`'s `OnceCell` is the same slot: the closure given to `get_or_init` or `get_or_try_init`, written at the call that is awaited, runs its future itself (`fills_a_cell`), as does one held in a `let` just before (`fill_in_place`) or given as a parameter (`run_given_futures`), and an error gives the claim up. A panic ends the program, so none is left half made. What a function hands on from one, as `INSTANCE.get(T::new)` of a type of the program over it, is a copy as well (`World.hands_on_memo`). A `clone` is a slot of its own (`clones_apart`), and so is that of a `DashMap` |
| `static` `Mutex`, `RwLock`, `OnceLock` | its slot, made on the first use; `Globals` holds the number, so the static is the lock itself wherever it is named |
| `task::Waker` | in a program with a `Wake` of its own an enum, `Waker`: `Task`, the runtime's notification, `Noop`, and one variant for each type whose `Wake` the program reaches, which holds its `Arc`. That `Arc` is always a handle, so `will_wake` compares slots and `strong_count` counts the wakers. `clone` and drop are those of any enum, and `wake` and `wake_by_ref` call the `impl` (a `wake_by_ref` it does not give wakes a clone). Without a `Wake` it is the notification alone. A `Wake` of a type with parameters is a gap |
| `futures-task` | mapped: `ArcWake` is std's `Wake` by an older name, whose `wake` may be left out, `waker` is `Waker::from`, `waker_ref` a `&Waker` that ends nothing (`World.lent_waker`), `noop_waker` the `Noop`. `FutureObj`, `Spawn` and `WakerRef::new` are gaps |
| `Event` and `EventListener` of `event-listener` | a slot with the list of those who listen (`rt.Listeners`), and that slot with the listener's number. Each notification goes to the first in the list that has none; one that ends notified hands it on, by `notify_additional` where it came so, and `discard` does not. Whom to wake is woken once the slot is let go. One function per operation stands beside the program's state (`World.event_functions`), as a waker may be a type of the program. Gaps: tags, `listener!` and what else listens on the stack, a call on a type parameter bounded by `Listener`, `{:?}`, and an `.await` that a `timeout`, a `select!` or an `abort` can end |
| `AtomicWaker` of `atomic-waker` and of `futures-core` | a slot with an `Option<Waker>`: `register`, `take` and `wake` are one `replace` in it, and what comes out is dropped or woken after the slot is let go. A `register` beside a `wake` loses nothing, as the data is written before `wake` and read after `register`, both through that one lock (`lower_atomic_wakers`). Differs: where the `Drop` of the old waker itself calls `take` on the same `AtomicWaker`, it is handed the new one, where the crate answers `None` and wakes the new one |
| `oneshot` of `futures-channel` | the crate's own code over a slot for its lock, which only tries: `try_lock` answers `None` where it is held, as `lock_api`'s does (`thir/std_names.blood`). The `Debug` of an end is a gap |
| `mpsc` of `futures-channel` | the crate's own code, so its bound, who waits for room and its end are the crate's, over a queue that is a slot with a list (`World.call_queue`): one lock per `push` and per `pop_spin`, so no push is seen half done and `Inconsistent` never occurs |
| a `Clone` written out that does more than copy the parts, as one that counts the senders | a function beside the type, `clone_`, which each `clone` of such a value calls, or of an `Option` of one through the `match` std runs (`World.call_own_clones`). A type whose `clone` only copies parts of which one is such a type has its function too. A clone of a `Vec`, an `Option`, or a struct or enum without type parameters whose `Clone` is derived, that holds one is made part by part (`World.recopied`), and that part by its `clone_`; of a tuple, an array, a map or a generic type it is a gap, as a copy of the whole would leave out what the `clone` does. What such a type only names or has behind an `Arc` does not count. One whose `clone_from` clones part by part, or whose `clone` of a boxed `dyn` is `Box::new(self.clone())` for every type that has the trait, is a copy; a boxed `dyn` that may hold one that does more is a gap where it is cloned itself, and so is a clone of a part whose type has no translation. What is read out of a union is lent, so its clone is a `to_owned` |
| `rx.recv().await` where the `poll` binds what the stream gave, `St::Item` | the item of the stream it is awaited on (`World.plain_body`) |
| `arc_swap`'s `ArcSwap<T>` | a slot that holds the `Arc`, as a lock's is: `from_pointee` and `new` make it, `load` and `load_full` copy the `Arc` out, `store` replaces it. The crate is not translated: it is raw pointers and per-thread lists. Its other calls are gaps |
| `smallvec::SmallVec<[T; N]>` | a `Vec<T>`, as its `IntoIter` and `Drain` are those of `Vec`; the crate is not translated. A call of its own that `Vec` has too is that of `Vec`, `from_slice` and `from_buf` copy into a list, and `inline_size` answers `N`. `spilled`, `capacity`, `insert_many`, `into_inner` and the rest are gaps. So its items end as those of a `Vec` do, and a list that spilled is freed |
| an `if` with no `else` that asks `capacity()` and only gives room back (`shrink_to`, `shrink_to_fit`), or calls a function of the program that only reserves (indexmap's `reserve_entries`, itself written empty) | nothing: Blood has no number for the room a list holds, and no other use of it is answered |
| `bitvec::vec::BitVec`, `BitSlice` | `rt.Bits`, a bit a place in words of 64; the crate is not translated. `repeat` (`bitvec!`), `new`, `set`, `[i]`, `len`, `get`, `push`, `pop`, counting and finding are written; the element type and order show only in the memory, which is a gap like any other operation |
| `cpp_demangle::Symbol` | the crate is not translated: `new` of text and `demangle` are `runtime/demangle.blood`'s, a port of the crate's grammar and printer for its default options, which writes the same text (`tools/demangle/compare` holds the two side by side). Its nodes name each other by place in one list, as types that hold each other make `blood check` exponential. Other options, `Symbol::new` of bytes and `Display` of a `Symbol` are gaps. `demangle.blood` goes into `rt.blood` only of a program that calls it. Compared on 126,017 `_Z` names exported by libstdc++, LLVM and Clang, Mesa, ICU, Qt and the system libraries: the text is the same for every one, and so are the 57 refusals (all at parsing); no difference on 26,614 broken names either 
| `LazyLock` statics, and `once_cell::sync::Lazy`, which stands for the same type | a `Globals` service holding each value; reads are copies, so the value may hold nothing that changes through a shared reference or has `Drop`, but for what a lock in it, or in a struct of it, holds, which the copy only names. A lazy one is made by a generated `NAME_force`. A layer holds 500 statics at most (`Globals`, `Globals_2`, ...). It keeps its handles in records of 32, made and ended by functions of their own, and those in one record, `GlobalsState`: Blood refuses a layer whose checked record passes 16 MiB, which grows with its own `let`s times its functions. `Sites` is one layer (tested to 500), on an 8 MB stack |
| `static` `Once` | how far it has got, held by `Globals`; `call_once` runs its closure the first time, and re-entering it panics where Rust hangs |
| a `thread_local!` of a struct with `Cell`s of scalars or `RefCell`s, as `tracing`'s dispatch state, which is lent out and held on to | each `Cell` becomes a cell of its own (`rt.Atom`) and each `RefCell` a slot that is never let go, so every copy of the struct reaches them and `&State` is the value. A struct that derives `Clone` is left as it is. A `Cell` of anything else, one in an array, and those of the structs it holds by value are slots, `Cell::new` putting one; every `Cell` of that type in the program is then a slot, unless a struct deriving `Clone` has one, where the thread-local stays a gap. The closure given to `with` takes a capture it is sure to move on (no branch or loop, the value itself handed to a call, a constructor or a `let`); one it only reads or may skip is a gap |
| every other `thread_local!` | a slot of the slab per thread; C keeps in `_Thread_local` storage which one is this thread's. A `RefCell` or `Cell` lends its slot, so a borrow Rust refuses panics. A thread that makes a value without drop work lets go of the slots of ended threads; a value with a cell inside its cell is a gap. A value with drop work is ended by its thread (next row) and is lent, never copied. A value that changes is a gap unless it is itself a shared handle, which a copy names. A shared borrow moves the value out of its slot and back where the closure cannot come back to the thread-local (it names it nowhere and runs only std code on std types), and copies it otherwise. A `with` closure that returns early stays a function |
| a `thread_local!` value with drop work | C keeps, per thread, what it has made; a generated `locals_end` drops them, the last made first, until none is left, as a `Drop` may make another. It runs after `main`, at the end of a spawned or scoped thread once the result is stored and before `join` returns, and before `process::exit`, which in Rust drops these and no other value. An ended value is never made anew: `with` panics and `try_with` answers `Err`. Threads of a pool never end, and a panic ends the program without any of it (Rust drops those of the panicking thread) |
| a thread-local of any other form, where it is used | a panic in place of that expression, reported; the rest of the function is translated, so a path the program never takes stops nothing |
| C and assembly files | every `.c` and `.S` file in the output is built by `package.blood`; C symbols start with `bc_` |
| a static library that a crate's build script makes (`rustc-link-lib=static=`) | the library itself, copied to `native` in the package and named in `package.blood`: C and assembly that a crate carries, as ring's, aws-lc's and libwebp's, stay what they are, and cryptography is never written anew. It is named only where the program calls the crate's C. It is built for one kind of machine: another needs a translation made there. A library of the system is only named. Not handled: two crates whose libraries have one file name but differ (reported), `+whole-archive` and `+verbatim`, a library that only `#[link(kind = "static")]` names, a shared library that a script builds |

Where this table turns out wrong, change it together with the code.

## A `&mut` that is held or chosen

Blood passes `mut` to a call but has no `&mut` to keep, so what is kept is the place, by the first
of these that names it. A copy would be a silently wrong answer, so anything else is a gap.

| Rust | Blood |
|---|---|
| a `&mut [T]` a function answers with, or a struct keeps | Blood's `[T]`, a view, which writes reach the owner through. One kept in a struct is lent to it (`rt.lent(mut v[1..])`), and a call's is named before it is written through. A call's answer counts only where the function visibly lends a part of a `&mut` parameter: any other view Blood may only read, and a slice of an answer cannot be lent, so both are gaps. Blood cannot point such a view further along and keep writing: a parameter that is only ever pointed further into itself (`dst = &mut dst[n..]`) keeps the whole view with its start and end beside it (`emit/views.blood`), and assigning any other is a gap |
| `let x = &mut a.b[i]`, `v.get_mut(i).unwrap()`, `v.get_unchecked_mut(i)` | `x` is another spelling of the element; the index is worked out once |
| `v.get_mut(i).ok_or(e)?` of a list, a range of one or a map, with `ok_or_else`, `context` and `with_context` | the element where there is one; else the same `?` over an empty `Option` returns what the adapters make of it |
| `v.get_mut(i).and_then(Option::take)`, `.map(std::mem::take)` | what is taken out of the element where there is one, `None` where there is not |
| `if let`, `match` or `let` on `v.iter_mut().find(..)`, tuple and struct patterns too | the position of the first element that passes is searched once, and what is bound is another spelling of the element or its parts at it |
| `x.as_mut().and_then(|m| m.get_mut(k))` of a hash map, opened by `if let`, `match` or `let else` | the value at `k`, in the map moved out of `x` and moved back as the borrow ends |
| `part[i] = v`, `part` being `&mut list[lo..hi]` or a chunk of it | `list[lo + i] = v`, after the check Rust makes against the part |
| `o.as_mut().unwrap()`, `match o { Some(ref mut x) => x, None => return }` | `let .Some(x) = o else ..` and `defer { o = .Some(x) }` |
| `let x = match o.as_mut() { None => return .., Some(x) => x }`, or of a `Result` whose error is not named | the `let Some(x) = o else ..` that it is |
| `let x = o.as_mut().ok_or(e)?` where `e` is the very error answered, also as `Ready` of a `poll` | `let .Some(x) = o else { return .Err(e) }` (`let_else_refused`). So too `let x = o.ok_or(e)?` of an `Option<&T>`, also where `?` converts `e`; where it is not the whole of a `let`, `match this.x { .Some(v) => v, .None => return .Err(e) }` of a field (`lent_or_left`) |
| `ref mut` of a counted handle that is only followed, as the `Arc` in `let inner = self.inner.as_mut()..` | the handle, a number: nothing is stored back, so the rest of `self` may be changed meanwhile (`World.binds_handle`) |
| `match self.out { Out::Buf(ref mut b) => b.flush(from), .. }`, `b` a struct of references that `flush` writes only through | `let b = found.clone()` and nothing stored back: the copy lends the same bytes (`World.written_through`). One whose method writes the struct itself is taken out, or a gap where Blood cannot |
| such a local, where the block names the owner again after the local's last use and declares nothing in between | the lines up to that use are a block of their own, so the copy is stored back first |
| such a local of a value behind a lock guard | stored back before each release of the guard, `drop(guard)` included; a guard dropped on only some paths is a gap |
| `let x = o.as_mut()?`, `o.get_or_insert_with(f)`, `get_or_insert(v)` or `get_or_insert_default()` in a body that holds values with drop work, as behind a lock guard | `x` is an ordinary local that owes `o = Some(x)` where it ends; the pass that ends locals writes it on every way out, before what was declared earlier is released. Where `o` is named after the last use of `x`, the lines up to that use are a block. A value with drop work is moved out, leaving `None`, and moved back. A place with an index on the way stays a gap |
| `o.get_or_insert_with(f).insert(..)`, `*o.get_or_insert(v) += 1`, `o.as_mut().unwrap().push(..)` | the empty `Option` is filled, its value moved out for that one expression and put back |
| `this.matcher.imp.is_match(&mut this.cache.value, s)`, `matcher` a borrowed struct of the program | Blood takes a view of one field and a `mut` of another for one use of the struct where the first lies behind a borrow, so the call is made in a closure that is given the two as they stand, `rt.beside(this.matcher, mut this.cache.value) { part, mut own => .. }` (`World.beside_view`). Only where neither needs a step of its own first |
| `let Matches { re, ref mut cache, ref mut it, .. } = *self; it.advance(|x| re.search(cache, x))`, or the same with `self.cache` in the closure | the fields the closures name are lent beside the receiver by a function written for that call, which says their types: `Matches_next_apart_1(mut this.it, this.re, mut this.cache)`, in which the call stands (`World.lent_beside`). Where the answer's type is generic or lends, or the closures name anything else, the call stands in a closure given to that function, which Blood refuses where the receiver holds a slice: it might keep the one lent beside it. Closures that write no field get copies of what they read. A closure that names the whole struct too is refused by Blood |
| `v.dedup_by(f)` whose closure leaves early | the closure stays a function, lent the item at hand and the last one kept, both taken out of the list for the call (`rt.dedup_changing`), so what it changes in either is seen. A gap where the items have drop work |
| `result.map_err(closure)` and the like on `Option` and `Result`, whose closure takes a local with drop work (`World.open_taking_closures`) | the `match` std runs, with the closure's body in its arm: what the closure took is named before it and ends after it where the closure did not run or did not use it up. A gap where the closure returns early or takes a part of a value |
| `let mut it = own.enumerate().peekable()`, `own` an iterator of the program's, with `peek`, `next` and one `for` over the rest | what `peek` looked at is kept in a local beside the iterator (`World.peek_ahead`), which is stepped when Rust steps it and ends where the `for` does. Only where an item has no drop work. A list made ahead would run its `next` too early, or for ever |
| `let mut it = own.skip(1).enumerate()`, `list.iter().zip(own)`, `own.fuse()`: an adapter over an iterator `own` of the program's, held and stepped by hand | the struct of the chain keeps `own` itself and asks it when Rust does (`source_own` in `World.build_object`; `rt.fuse`). Where only a list of the items would do (`chain`, `flat_map`, `flatten`, `zip` with `own` on the left of a list, `fuse` over an adapter, drop work) it is a gap, `LISTED_EARLY`, unless nobody can tell when `own.next` runs (`World.next_seen`): it prints nothing, calls nothing unknown, writes through no reference and can end |
| `trait Lend<B> { fn lend(&self) -> &B; }`, `B` a number, a text, a list or an array in some `impl` | the trait answers `B` itself, and every `impl` a copy (`World.lends_bare`), a stub included, which is signed as its trait declares: Blood hands a number over by value, so none can be lent, and an `impl` has to answer what the trait says to the letter. A gap where a copy could be told from the loan: shared cells, drop work |
| `impl<'a, T> Step<&'a T> for S` of a `trait Step<A>` whose methods take `a: A` and answer nothing of `A` | the trait is over the value, `Step<T>`, in the `impl` and in every bound (`World.trait_given`): the method is given a copy of what the reference lends. A parameter that only the argument says, as that `T`, Blood cannot infer, so the methods are generic functions, also where the block says an associated type outright (`World.apart_by_argument`) |
| `impl<S: Narrow> Scale<V1> for S` beside `impl<S: Broad> Scale<V2> for S`, bounded by traits of the program | the methods of both are generic functions, defaults and methods with parameters of their own included, and a call goes to the one whose argument fits (`World.one_of_blankets`): written per type they would give one type two impls of a trait. A gap where a call does not say the trait's argument |
| `replace_append(&mut self, ..)` of an `impl Replacer for &String`, `&Vec<u8>` or `&Cow<str>` | the text or list itself is lent, however many references it is behind (`text_under`), unless the function answers a view |
| `c.encode_utf8(&mut buf)` into a buffer that is looked at | the bytes are written there and the text comes back as a copy (`rt.encode_utf8`). A gap where the answer may be written through |
| `for hook in self.into_iter()`, where the function only wraps each item of a list with drop work, `self.interceptors.map(Enabled)` | the items are wrapped into a queue first, which nobody can tell, and what the loop does not reach ends with the queue (`wraps_items`). A closure that does more is a gap |
| `next` that answers `Option<&[T]>` and takes one out of an `Option` it keeps, as an iterator over the chunks of a list does with its last | every answer is a copy (`answers_taken_list`), as is the list taken: Blood ends what the place lent as it is emptied. Such an iterator owns its lists from the start (`own_taken_lists`), so a struct that holds one can be kept on a stack and replaced. Only where a copy reads alike: no cell, no function, no drop work in `T`. It costs a copy of the lists for each iterator made |
| `impl<A: AsRef<[u8]>> AsRef<[u8]> for Aad<A>` | the wrapper and its block are copied per type given, as Blood has one block for all of them; the bytes of a text it holds are lent by the text (`rt.text_bytes`) |
| a method that takes by value a struct holding another struct that holds a `&mut`, as an entry around an entry: `fn remove(self) -> V { self.inner.swap_remove() }` (`lend_held_selves`) | it takes `mut this`, as the inner one does, so the inner value is changed where it stands and given back. Such a method that answers a `&mut` out of the struct is written so too, but a call of it on a struct made on the spot is a gap |
| `last` that an iterator of the program writes itself, answering a reference | it takes `mut this`, since the iterator owns the list the answer is lent from; an iterator made on the spot is named first (`call_last`) |
| `type Raw = RawBytes<{ size_of::<u32>() }>` in an `impl`, and `impl RawBytes<{ size_of::<u32>() }>` | rustdoc leaves the argument out, `{ _ }`: it is read from the bodies of the block's functions that take or answer that type (`computed_bindings`, `computed_owners`); a block with no such function keeps the gap |
| a tuple variant that holds a struct with `&[u8]` in it, of an enum that a lock, a slot or a shared handle holds, as webpki's `CertRevocationList::Borrowed`, or that an error without a lifetime holds, as its `ExtendedKeyUsage::Required(KeyPurposeId<'static>)` | a layer keeps no view, so the variant has the parts of the struct as a tuple, the bytes copied once as the value goes in (`List.kept_1_0`), and lends the struct wherever it is bound (`List.lent_1_0`): `keep_celled_variants`. The struct itself keeps its views everywhere else. A derived `==` or `Hash` asks what is lent, so one written by hand for the struct is asked. Not handled: a variant with named fields, a generic struct, a pattern that looks into the struct |
| `next` of an iterator that moves a slice on in its own field, walked in a hand-written `fmt` | `next_apart`, a second form that takes the iterator by value and answers it beside the item (`World.steps_apart`): moving the slice on behind a `&mut self` takes `rt.Mem`, and a `fmt` has no effects. Not handled: a `next` that hands `self` on whole, a generic iterator, a step outside of a loop |
| `x.try_into()` where `x` is of the wanted type already, as `impl TryInto<Length>` given a `Length`; `usize::try_from(length)` by an impl of the program | the first is the standard library's own and always `.Ok(x)`, whatever conversions the type has; the second is found through what it converts |
| a trait's `fn of_mut(list: &mut [Self]) -> &mut Self`, without `self`, as image's `Pixel::from_slice_mut` | `-> view Self`, in the trait and in each impl. What writes through the answer is a gap |
| `match self { Integer(s) \| BitString(_, Bits { data: s }) => Ok(s) }`, where the enum has the bytes of one variant as a list of its own and another variant lends them | an arm for each, and `self` taken as a `view`: Blood lends what an arm binds out of nothing else |
| the constant of a trait for `&[u8]` beside another for `Vec<T>`, as asn1-rs' `Tagged::TAG` | what the impl for `&[u8]` writes, put where it is asked for; a gap where that is no plain value |
| a struct over a store that is a lent list, `LiteMap<K, V, &'static [(K, V)]>` | its order, its default and its empty value are gaps: Blood lends no empty list out of nothing, but for bytes, which an empty text lends |
| `let part = part.as_deref_mut()` of an `Option<&mut T>` that a function is given | the parameter itself, lent on where it is: `rename_lent_options`. An `Option` of a struct that keeps a `&mut [u8]` is handed on, but changing it inside the arm is a gap: Blood changes nothing within a pattern and puts no writable slice back |
| `fn convert<F>(e: Err<F>) -> Err<E> where E: From<F>` with `e.map(Into::into)` in it | a copy for the types of each call (`asks_from`): between two parameters only they say which `From` it is |
| a dependency's `impl From<X> for Y` where nothing the program reaches names `X` | left out as unreached (`converted_from`) |
| `self.difference(other).cloned().collect()` in a generic function, over an iterator of the program | the function gets the bounds that iterator's `next` asks for (`walks_own`), and the list gets copies of the items, not views |
| a constant of a struct with `&[T]` fields, as rustls' FFDHE groups | the struct has the lists as its own (`own_taken_lists`): a constant is no view of a literal |
| `let mut found = None` of an `Option<&String>`, given `Some(..)` in a loop | an `Option<str>` that has the text (`text_options`): a view would end with the turn of the loop. One lent to be written is left alone |
| `(a, b, ..).eq(&(c, d, ..))`, `cmp`, `partial_cmp`, both tuples written there, of a type parameter or more than four parts | compared part by part, all parts made first (`World.parts_compared`) |
| a type whose block has a parameter that only a bound says, or that names a type of a type, as serde's `SeqDeserializer<I, E>` with `I: Iterator<Item = T>` and its `MapDeserializer<I, E>` with `<I::Item as Pair>::First: IntoDeserializer<E>` | copied per type argument; the bound says `T` once `I` is known (`said_by_bounds`), and a bound on a type of a type is kept with the first parameter, as `Item::First` (`read_where`, `settle`) |
| a type whose `Display` block has a parameter the type does not name, as `B` of `I: Iterator<Item = B>` in chrono's `DelayedFormat<I>` | copied per type argument (`Program.shows_items`); `B` is what the iterator given yields (`World.settle`) |
| `write_char` that a writer has of its own | called by the `write_char` of `rt.Write`, whose default writes the char as text; a writer behind a `&mut` in a struct is a gap |
| `fn inner(w: &mut (impl Trait + ?Sized))` declared in a function | its parameters are read from the source line (`unnamed_params`); a bound with arguments is a gap |
| a length named by a constant of another module in a trait's method | the only constant of that name in the crate (`Program.number_lengths`) |
| `&[T; N]` answered of a part of a list by `try_into().unwrap()` | the array itself, made there (`made_array`) |
| `.unwrap_or_else(\|\| panic!("no {i}"))` for a `&[T]` | the panic is a statement of its own and the arm answers by a second one that is given no message: Blood takes the list for lent by the text made for the message |
| a function that answers a `&T` or `Option<&T>` out of a local that is pointed elsewhere as it goes, or out of what `?` took from a borrowed `Option` | a copy (`answers_copies`), where nothing in `T` changes through a shared reference |
| `self.0.id.as_ref()` answered as `Option<&T>`, where `self.0` is counted (`lends_out_of_cell`); the `&str` of a `Cow` in what an arm binds (`arm_text`) | a copy, made at each call: the lease, or the arm, ends before the answer is used. A `T` with a cell in it is left to Blood, which refuses it |
| a `BTreeMap` whose values are references to structs, walked | its keys are listed and each value found again by its key (`rt.tree_lent`): `blood build` refuses a list of pairs with a view in them, which `blood check` lets pass |
| `let mut at = &mut tree` moved down with `at = at.child(name).unwrap()`, where nothing else names the local `tree` | `tree` itself becomes a copy of the part each time and `at` is a name of it (`walk_owned`). Only where every way answers from a call lent all of `at`, no closure catches it, and ending the rest cannot be seen: no `Drop` of the program, nothing of the system's to close |
| `entry(k).or_default()`, `or_insert*` and `get_mut(k)` of a `BTreeMap`, used at once, held in a local, or opened by `if let`, `match` or `let else`, or `get_mut` in a chain of conditions | Blood lends no value of its ordered map to change: it is removed, changed, and inserted again as the borrow ends, where nothing else in that stretch can see the map. `*entry = v` names `v` first, as Rust does, so it also serves a match arm, as one that binds the map out of a `&mut` enum. A `remove` of the same key as a statement while the value is out (`if *n == 0 { map.remove(&k); }`) leaves it out: a flag stops the put back, where the value needs no drop work and the key is not assigned. A `get_mut` between other conditions of a chain puts what follows it inside its `if` |
| `retain` of a map | a `HashMap`'s values are changed where they lie and the rejected keys removed after; a `BTreeMap`'s are taken out in order and put back |
| `chain` where a side has no positions, as a mapped one | that side is collected into a list first, when its closures change nothing, cannot panic and run none of the program's code; a `flat_map` or `flatten` is listed so too, its closures looked through down to the iterators they make. Where std alone collects the chain, every side is listed in turn, whatever it runs |
| `impl IntoIterator<Item = &mut T>` as a parameter | the list itself, `mut Vec<T>`, walked in place; a caller passes the list whose `iter_mut` it gives, directly or through a method that only answers it. Anything else given, as a filtered one, is a gap |
| a non-exported struct keeping `slice::IterMut`s, as clap's `FlatMap::iter_mut` | it keeps `slice::Iter`s, and lends for reading, where nothing can be written through it: its only methods are the iterator traits', every call that makes one is what a `for` walks, and what that `for` binds lent is only read. Else a gap. Rust holds the list borrowed while one lives, so copies answer as the list does (`emit/read_only_lends.blood`) |
| `for x in` a list whose body keeps something borrowed from `x`, or writes `&mut self` while the list was found through a reference `self` holds | the list is walked by its positions, or as a copy of its own: a view Blood takes from the item of a `for` ends with the turn, and one taken through a field of `self` holds all of `self` |
| `x.as_mut()` opened by `if let`, `match`, `let else` or `?` | the same as matching `&mut x` |
| `x.as_mut().map(f)`, `and_then(f)`, `is_some_and(f)` | what `x` carries is moved out for `f` and put back as it ends; one whose answer borrows from it is a gap |
| `o.and_then(|r| r.get::<T>())` where the generic `get` reads its `Option<&T>` out of a `dyn Any`; an `Option<&U>` a trait names, kept as `result` while drops run | an `Option` of the value, a copy, as the function that is called or left answers it |
| `map.and_then(|m| m.get(&k))` of a map of `Box<dyn Any>`; a wrapper that only calls such a getter | `Option<view DynAny>`: the map lends it, though the type is written as a value elsewhere; the wrapper answers what the getter does |
| `x.and_then(|s| s.first())` where `first<T>` is written once and lends its `T`, a `Copy` type here | `Option<view T>`, as that function answers it, though a `Copy` value is spelled by value elsewhere |
| `x.map(|o| o as &dyn Ids)` | an `Option` of the enum by value, made of a copy of what `x` lends |
| `let s = match map.get(k) { Some(Array(s)) => s, .. }` where the other arms leave and the function answers a type that holds a view; or such a match as what the function answers, as `Slab::get` | `s` stays a view, and the match opens one layer at a time: `.Some(entry) => match entry { .Array(s) => s, .. }` |
| `cx.peer.cloned()` of an `Option<&T>` held in a field | `rt.owned_option(cx.peer)`: a `clone` of an `Option` of a view holds the view still (`World.holds_lent_option`) |
| `fn key_ref(&self) -> &K` of a type parameter, also of a `Copy` struct | the receiver says `view`, `this: view Bucket<K, V>`: a copy of it, or what an arm binds, would end the loan with the call. A number built into such a receiver says its type, `Held { value: 7u8 }`: a `view` gives it none |
| `last(mut self)` of an iterator that answers a reference | takes `mut this`, as the loan lies in the iterator; a call on one made on the spot names it first |
| `fn field_map(&self) -> FieldMap<Self>`, `Context::new(s: &S)`, where the struct keeps the reference in a view field or an `Option` of one | the parameter says `view`, and a trait's method says `from { this }` |
| `self.codec.as_mut().unwrap().get_mut()` as what a `fn(&mut self) -> &mut T` answers | the function lends it, `let .Some(found) = this.codec else { .. }`: whoever writes through it opens it at the call |
| `cache.update(cache.next)`, a method that changes what an argument is read from | the argument is named first, but for a number |
| `.field("state", &self.held.as_ref().map(|s| &s.state))` with a part of a type parameter | `debug_option_by(mut f, this.held)` with a closure that shows the part |
| bytes that a trait's method lends beside an error, as `poll_fill_buf` | `?` and what hands them on copy the error: Blood takes it for lent too. Handed on out of a reader that an enum holds is a gap: Blood changes what an arm binds as a copy only, which lends nothing |
| `if let Some(x) = o.as_mut() && more`, without an `else` | the chain is written as one `if` in another, so the first `let` stores back as a lone one does |
| `ref mut` into an enum variant, or a variant within one | the arm takes the value out, leaves a variant that holds nothing (or the same one with an empty list, map or string), moves what it held and stores it back through `defer`, so a write costs no copy of what is there; where nothing empty can be left, and where the match is stored back after a call or assigns the matched place, it binds copies; refused where the arm could reach the matched place another way or let the reference out, which what a call through a closure is given does not; the same for `Some(Variant(..))` of a `get_mut`, `last_mut` or `find` of a list or map, the element tested in place |
| such an arm with a guard that reads nothing the pattern binds | the guard is kept on the arm; a name for all of a `&mut` scrutinee beside it (`s => *s = value`) is the place itself. Clap's derived `update_from_arg_matches_mut` is these: a derive gives all it writes one place in the source, so what an arm or a guard holds is walked, not told by where it stands |
| such an arm that matches on a call, which alone is handed what was taken | the copy is stored back once the call has answered, before its answer is taken apart, so the arm may write the matched place |
| such an arm, the branch of an `if let`, or what follows a `let .. else`, that assigns the matched place a new value, as a state machine does | what was taken is stored back on the ways out that have not assigned it; refused where the old value has drop work |
| `let Some(Kind::A { x, .. }) = v.last_mut() else { .. }` | the element is reached first and tested for the variant second, each failing into the `else`; what it held is taken out and stored back through `defer` at the end of the block |
| such an arm on a local that is an element of one field, as `frame` of `self.frames` | other fields of the same owner, as `self.output`, may be named in it |
| `*(if c { &mut a } else { &mut b }) = v` | the assignment goes into each branch |
| `f(if c { &mut a } else { &mut b }, x)`, a method of such a choice, and `match` alike | the call is written in each branch; a closure call too; its other arguments must be inert, and those before the chosen one literals or shared references |
| `let x = if c { &mut a } else { &mut b }`, or a `match` of places | the number of the branch is kept; `x` is a copy of the value there, stored back through `defer`. A branch may run statements before it answers, where it declares nothing, before the release of a guard that leads to a branch's place, and only where that branch took it |
| `let x = match &mut e { A(a) => &mut a.f, B(b) => &mut b.f, C => return .. }` | the statements that use `x`, which declare nothing, are written in each arm |
| `let x = if let Some(x) = e { x } else { return }`, or the `match` | the `let else` it spells out |

A copy that is stored back is allowed only where nothing in the rest of the block or arm can see the
place it came from, other fields of the same value aside, and no `&mut` leaves it. A lock guard is
released before the block's `defer`s run, so what is reached through one is put back by lines before
each release instead.
Where the place is named after the last use of the local, the copy goes back right there: the lines up
to that use are a block, or, where they declare locals, the store stands before what follows them,
if nothing between can leave early.
Chains over `as_mut` that a pattern opens are first made the nested patterns they mean: a tuple of
them in an `if let` without `else`, `.filter(f)`, and in a `let else` `.and_then(Option::as_mut)` or
`.and_then` of a closure that captures nothing. A `&mut` taken apart into parts is taken apart where
it lies, never a copy of it: where there is no such place, a gap.
A `let` that reaches on past `get_or_insert_with` or its kin (`x.get_or_insert_default().entry(k).or_default()`)
is read as two: what is filled gets a name of its own, held as such a `let` holds it.
So is one of a part of `x.as_mut().unwrap()`, where each mention of the local then spells the part.

A `&mut` of a part of a value written where it is kept (a tuple, list, `Some`, `Ok`, `Err`, or what a closure
answers) would be a copy that takes the writes made through it: a gap where the function can write through what
it keeps (it answers a `&mut`, hands a value holding one to a call, or writes through a name that holds one),
and a copy where all of that is only read.
`let (a, b) = (&mut x, &mut y)` keeps nothing: it is one `let` for each name, which stands for its place. Where
an `if` or `match` chooses the tuple, the rest of the block is written in each branch, and what a branch binds
is renamed so that it hides nothing the rest names.

Rust tells two locals of one name apart by where each is written; what a closure or macro brings to another place would not be. So a
local gets a name of its own (`x_2`) where another of its name is still meant beside it: the parameter or a local of a closure that is
written into a loop or where it is called (`let x = 100; v.iter().map(|x| x + 1).map(|y| y + x)`), and what a macro binds
(`let x = 1; $e + x`). `World.names_apart` marks them; where nothing collides, no name changes.

A `&mut` local that is only ever read through is a shared borrow by another name, and is translated as one. Pointing a `&mut` local again at the place it already names does nothing.

A function whose body only looks an element up in a list or map of its `&mut` first argument and hands
on its parameters, as `fn get_mut(&mut self, k) -> Option<&mut V> { self.map.get_mut(k) }`, is not
called either: the caller makes that lookup on the field, and opens the element as any other. So it is with
`fn request_mut(&mut self) -> Option<&mut Request> { self.request.as_mut() }`. What is put into such a place is worked out
before the `Option` is opened, and an `expect` that finds nothing says its own text.

A function that answers a `&mut` into a map's entry on every path (`entry(k).or_insert(..)`, or what
another such function answers) is only translated as what `*f(..) = v` calls: it takes `v` first and
assigns it where it would have pointed (`emit/chosen.blood`). Any other use of it is a gap, as is such
a function that is a method of a trait or generic.

A function that fills an `Option` of its receiver with `get_or_insert_with` or its kin, works on it and answers a field of it, as clap's
`pending_values_mut`, stays called and answers nothing: its caller names that field behind the call (`emit/elements.blood`).
So does one that only fills it and answers its `&mut`, as the cache getters of regex-automata do, and one that fills it by hand
and answers `self.signer.as_mut().unwrap()`, as aws-smithy-eventstream's `DeferredSigner::acquire`: the caller opens the field.

A function that only answers a `&mut` of a field or element of an argument, or of what an `Option` there
holds (`self.obj.as_mut().unwrap()`), is not called: its call is
replaced by the place, so whatever is done with the `&mut` is done to the owner. So are `index_mut` and `as_mut` that a type of
the program implements so, where it has one of them (`IndexMut<Id>` for `[T]` or `Vec<T>` is found through
`Id`), and one that only takes its receiver apart for a field (`let (_, b, ..) = self; b` on a tuple) is that
field; any other such implementation is a gap. An index it computes
from its arguments (fields, casts, arithmetic, a method that only does those) is written into the caller, which then reads an argument
a second time, so that argument must be a place. A trait's method is
such a function where the receiver's type is a struct or enum of the crates with one `impl` of the
trait; on a type parameter or a `dyn` it stays a call, and a write through it a gap.

Such a function may first count a use or mark a field (`self.recording.touch()`): an assignment of a
number, or a call that answers nothing and is given parts of the arguments. Those lines are written
before the statement that makes the call, and only where the call is the first thing the statement does.
Where the receiver is reached through a value the statement itself makes, as `list()?.stream_mut()` through
a lock guard, that value is named first and the statement becomes a block, at whose end it is let go.

A method that only answers `&self.field` as a slice is that field where it is called, for another reason: Blood
lets what a call lends go no further, neither into the caller's answer nor to a function whose answer may hold it
(indexmap's `as_entries`). The method is still written, for where it is a value.

A function that answers a `&mut` of an element of one list of its argument, which element being found as
it runs (find the thread, or add it and answer the last), is translated to answer the element's number
(`emit/slots.blood`). Its caller takes the number in a `let` before the statement and names the
element. The right side of an assignment is taken before that, as Rust takes it; a statement that does
anything else first is a gap. Such a function used as a value is not handled.
A function that only passes on what such a one answers of a field of its argument, as clap's `ArgMatcher::get_mut` does of its map, answers the
same places behind that field (`emit/elements.blood`).

One that answers a `&mut`, or an `Option` of one, of one of several places of its `&mut` argument
(fields, and elements found by a loop or a test, also one list within another: `a.lists[i].posts[j]`)
answers which place and the numbers of the elements, two at most
(`emit/way.blood`). Its caller writes what uses the `&mut` once for each place, where the place is
named as any other: the statement, or for a `let` the statements up to the last that names it, or the
arm of a `match` or `if let`. A `let` of a number or a `String` has only its own value written so. Nothing
is copied or taken out of the owner. At most four places, and none written among another's. Used any other way
(`let else`, a method of the `Option` beside `is_some` and `is_none`, the function as a value) is a gap.

Types that hold a `&mut` of what made them, as a map's own `Entry`, lose that field where every value
is made by `M::entry(&mut self, ..)`, or a function that only hands it on, and is used where it is made
(`emit/entry_held.blood`, the one place that decides it): the methods that reach it take the owner as
their last parameter, the caller names the entry first and passes the owner, and what answers a `&mut`
of the owner is a getter as above. A type that holds std's `btree_map` entry of a map that is a field
of `M`, as toml's `Map::entry` does, holds the key instead: the map's own where it has one, since a
key may carry more than it is ordered by. All its methods take the owner and ask its map. One that
would answer a `&` or `&mut` into the map answers the key, and its caller names it and takes the
element by `get` or `get_mut`, as any element of a `BTreeMap` (the key is copied, never a value).
Such an entry is matched on, or has a method called, where it is made; one kept on its own is a gap.
A type with a trait or derive, or used any other way, keeps the
field and the gaps it had.

One that chooses among fields of its argument, as a tally's `counter(t, stage, k)`, has its references
made the fields' numbers, types and all (`emit/chosen.blood`): arrays, `match` and `nth` move
numbers as they moved references. The caller names the field by an `if` for each. Only a body that does
nothing with them but move them, among fields of one number type; an answer that is only read is the
number of the field picked, not a &mut.

A `&mut self` method that answers `self` on every path, as a builder's setter does, is called for what
it does, and the receiver stands where the call did: `b.a(1).name("x")` is the two calls, then `b`. A
receiver made on the spot (`B::new().a(2)`) is first named, in a block that the calls of the chain are
added to and that answers it. On a place, the call has to be the first thing its statement does.
One with drop work, a `Drop` or cells, ends with the statement: its steps stand before that (`hoist`).

## A struct that holds a `&mut`

Blood has no `&mut` to keep in a field, and a copy would leave the owner unchanged, so the struct
holds the value itself: it takes the value as it is made (by `move`, where it has no lent slice, so
that a writer is not copied at each nested value) and hands it back to the owner. Methods then
write the field as any other. That is right only if every such struct is handed back, so a struct with
a `&mut` field may be made in two places only:

- in a `let` of a local that stays there, being read, written and lent to calls but never moved, or
- as the last expression of a function whose `&mut` parameters are what it holds, in `Ok` or `Some` too; a call
  of that function is then itself one of these two, past the `?` of a call that may refuse. Such a function is
  lent the value and keeps a copy, so where it refuses, the owner has what was written before.
  The struct may be put in a `let` first, worked on and then answered (`made_first`), where nothing after the `let` leaves early.

What a guard in a local holds (`&mut *cell.borrow_mut()`) is handed back before the guard is released, on every way out but the one
on which the making itself failed.

A `From` whose `from` only fills such a struct with its `&mut`, as `BeforeTransmitInterceptorContextMut::from(ctx)` or `ctx.into()`, is
written as the struct at each call, and not as a function (`open_cell_holders`, `fills_by_from`).

A struct made as a field of another counts too: `Auto { template: Template::new(writer, ..) }` holds the value of
`writer` in `template.writer`, and it is handed back from there (`inner_holder`). A `for` over a call that does nothing
but fill such a struct with parts of its arguments, as `state.strip_next(bytes)`, has the struct written out in a local
before the loop (`walk_made_holders`), unless a turn names what was lent.

One made in a call's first argument, `put(&mut Writer { log, .. }, v)`, is named first, in a block around the
call, and is then such a local; only where the call's answer cannot borrow from it.

The value goes back through `defer` as the block ends. Where the block uses the owner again, after
its last use of the struct and with no `return` or `break` between, it goes back before that statement
instead (a `println!` or `write!` that names the owner is found by what its arguments are made of). Where that use is in a branch on the
answer of the very call that uses the struct last, or past the `?` of that call, the call is named first and the value handed back behind it,
if its answer holds no borrow. A field `&mut dyn Trait` cannot hold the value: the trait's enum would hold itself. It holds an `rt.Handle`
to a cell with the enum (`emit/kept_dyn.blood`): the value goes in as the struct is made, `*s.field`
borrows the cell as a `RefCell` is borrowed, and the value comes back at the point above. `Debug` of such a field
borrows it too, so that of the struct needs effects (`World.write_kept`). A `&mut T` of a sized
type is kept so too where the struct does not stay in a local (`choose_cells`): it has a `Drop` and a method that
takes it by value, it is an argument of an enum of the program, as a visitor's event, it is read from through
a `R: Read` of its own, or an `impl` of it has another such struct as an associated type, as serde's `FlatMapSerializer`:
the one made of the other's field names the same cell (`pass_cells_on`). A `slice::IterMut` in a struct that is no iterator itself is such a field too: the list and how far it is
walked are in the cell, and the list goes back after the call the struct is made for (`keep_walks`). It can be walked on by a `for`
that names each item; any other use is a gap. A function over such a struct is copied per type and its trait methods need effects.
An event that carries one beside a borrow is lent to the visitor, not moved (`lent_event`).
A field `&mut R` of a generic struct given a `dyn` for `R` is such a field too where another type holds the struct (`TagReader<dyn EntryDecoder>`): the argument is written as the
handle and the functions over it are copied for the `dyn` (`keeps_given_dyn`, `over_kept_dyn`); making one is a gap.
Refused: a reader that is a plain `&[u8]`, and a pattern that takes the struct's `&mut` fields out. So receivers
can be nested in one another. A function that only puts its `&mut dyn` parameter into the field of the struct
it answers with (in `Some` or `Ok` too) takes the handle, and its caller fills the cell and takes the value
back. Such a holder has no hand-back of its own to order, so where the owner is used after the struct's last
use, the statements from its `let` to there become a block: the `defer` then runs before the use, and on
every `return` and `?`. A value with drop work or a view, a `&mut dyn` passed on into the field, and a
making that may fail while the owner outlives the body are gaps.

A `&mut dyn fmt::Write` field is kept the same way, in an enum of its own (`DynWrite`, `emit/kept_dyn.blood`), whose only
variant so far is the `String`; any other writer behind it is a gap. As an argument or in a `let` (`World.write_let`) a
`Formatter` may stand there too: it is taken into the enum and goes back after the call, or where the block of the `let` ends;
one that is used again in that block is a gap. A struct of the program whose `fmt::Write` only hands
on to such a field stands for its cell: a `&mut` of it kept in another is a copy of the handle, calls of `fmt::Write` on
it go to the cell, and its `impl` is not written (a bound on `fmt::Write` does not take it). A struct that keeps only
such handles may be given to a call whose answer can hold nothing. A writer made for one call from a `&mut`, as
`format_event(.., Writer::new(&mut buf), ..)`, has its cell for the length of that call. A `write!` through it keeps what was written before it
failed. Known difference: a `Display` that fails inside one panics ("a formatting trait implementation returned
an error when the underlying stream did not"), where Rust's `write!` answers `Err`.

A struct with a `&mut T` of its own parameter that a method of a trait takes by value, as a cipher is given its block, is kept so
too (`choose_cells`). A call that only fills such a struct (`Block::from(at)`, `at.into()`) is written as the struct, and one that
only answers what the `&mut` leads to (`block.get_out()`) as that place (`open_cell_holders`): the cell is filled where the owner is and
written to in place. Such a method called on anything but a place is a gap. The pair `{ in_ptr: *const T, out_ptr: *mut T }` with a
`PhantomData` of a `&mut T`, inout's `InOut`, is one such `&mut` (`share_pointer_pairs`): both pointers lead to one cell. One made of
two places is a gap, as is a pointer taken out of the pair.

A generic function given such a struct by value, as a visitor is given a `MapAccess`, has a copy of its
own for that type, which takes it as `mut` (`emit/holders.blood`): the caller names it, lends it and
hands the value back as for any local. The copy must only use it as a local holder may be used:
keeping it, dropping it or answering it is a gap, as is a trait's default method given one.
A method that takes it by value may answer it beside a value, as serde_json's `variant_seed(self, seed)` does in `Ok((val, self))`: the struct stays
where it was lent, the tuple has `()` in its place, and the name a caller gives that part is the local it lent (`answer_beside`). A tuple of
that kind that is kept whole or made of another such struct is a gap. The error of such a call is copied where an arm names it.

Where the value holds a function, Blood keeps every copy of it lent, so the maker takes it by `move` and
its caller moves it in, as clap's `Parser::new` does a `Command`; a caller that itself only borrows it is
a gap.

A writer that is a handle, a `&mut BufWriter<File>`, put into a type-parameter field by a function that answers a `Result` (an archive encoder over the caller's file), is not moved: the field gets a second handle of the same open file (`rt.bufwriter_alias`), which closes nothing, so nothing comes back, whether the making fails, the struct is dropped or it is consumed. The caller's buffer is flushed first, so bytes keep their order, and the second handle holds none. One difference: bytes reach the file earlier than in Rust, so a write error shows at the write and not at the flush, and bytes that Rust would lose at `process::exit` are written. It costs one system call a write. Other writers there stay gaps.

A function that answers `Ok(Holder { w, .. })` for a `&mut W` it was given (`lent_in_ok`), as `EncoderCore::new(&mut out)?`, lends the
writer to the holder on success, and the caller's local takes it back as for a maker that cannot fail. A `finish(self) -> Result<W>`
of such a holder, which only reads its fields, is given a copy where its answer is dropped (`keep_finished`). An answer that is kept,
a writer with drop work, and a maker passed as a function value are gaps.

A method that takes such a struct by value and answers nothing of it is lent it, so the value still goes back, unless
the struct has drop work of its own.

A struct made anywhere else, moved, or held while its owner is used is a gap, as is pointing
the field at something else. A `&mut [T]` field is a view and hands nothing back. A field whose pointee is text has
no value to hold, a struct C reads holds addresses, and one whose pointee is a type parameter is mostly an
adapter passed by value, which nothing could hand back: writing through those remains a gap.

An enum may keep the `&mut` too, where a method of the value kept makes it from `&mut self` and answers it (in `Some` or `Ok`
too), as serde_json's `serialize_map` does its `Compound`: every variant has one such field, and the other values written beside
it read nothing. The value is taken only as the answer is made, so a failing call leaves the owner as it was, and
`std.mem.replace` leaves an empty value behind. That one is never read: Rust's borrow keeps the owner from being named while the
holder lives, and the holder puts the value back (`E.held`) as its block ends, on every `return` and `?`. A method of the enum
that matches `self` and borrows what it keeps moves the parts out and puts the enum together again by `defer`, so that a call
costs no copy of the value. Every branch and `return` of the method may make the enum, and a method that only answers what
another of them does, as `serialize_struct` answers `self.serialize_map(..)`, is one too. A value whose type names a type
parameter has no empty one to leave behind: a gap. Not yet: a variant
without the field, and `if let` or a catch-all arm that borrows from it. A method of the enum that takes `self` by value, as
`end(self)`, takes it as `mut` in the same way, so the value is still there for the caller: an inherent one as it stands
(`lend_held_selves`), a trait's as the plain function described below.

A trait method that takes `self` in an `impl` for `&mut T` (serde's `Serializer`) takes the value where the trait declares it, and
would write a copy. Its body is a plain function with `mut this` (`take_by_mut`), and a call whose types are known goes there; a
generic function given the `&mut T` is copied for it. The trait and its signatures stay as they are: owned implementers move out
of `self`, which Blood refuses to do from a `mut` parameter, so the mode cannot change for them all. In the `impl` the method only
stops, for a caller that was not copied.
A struct that holds a `&mut` is treated the same way where such a method answers only `()`, as `serialize_str` of serde_json's
`MapKeySerializer`, or never names `self`: nothing is then moved out of `self`. A generic function that takes by value what such a struct may be keeps
its body for the copy that lends it.

Blood refuses a call of a trait method with `mut` on a value that holds a slice view, as serde_json's readers hold their input,
while it takes the same call of a plain function. So each `&mut self` method such a type implements has a plain function beside the
`impl` (`lend_view_selves`), with the same body, and calls whose types are known go there: also from a generic function that can reach such a call (`calls_over`; one that only stores the value, as a `new`, is not), which is
copied for such a type. The `impl` stays. Not handled: a call Blood sees on such a value without a copy (through `dyn`, or from a
generic function that cannot be copied), a generic `Self` whose view is in its argument, and `str` fields, which are no views.

## Iterators as objects

A chain that is held, passed or stepped, and whose closures run the program's code, is a struct the translator writes for that chain:
where its source is (a list and a position, or the ends of a range), what each adapter counts, and a copy of what its closures capture,
with a `next` that runs one step with the closures written inside it. Items are made only when asked for, so effects run in Rust's order
and stopping early runs no more of them. Nothing proves a closure pure to list a chain early.

- A capture by value or by shared reference is copied into the struct only where a copy cannot be told apart: nothing writes it while
  the iterator lives, and it holds no cell and has no drop work. A captured `&mut` is a gap.
- A function that is stubbed asks for no copy that names one of its structs, and one stubbed after its copies were made keeps the
  struct, with a `next` that stops.
- An object ends without running its closures: `end_object` drops what its source still holds, where it owns items with drop work, and
  the drop pass calls it. A chain that owns such items is an object whatever it runs, also a `map` or an `enumerate` alone, as only
  that keeps what was not taken. One with an adapter that can pass an item over is a gap, as is a `for` over such a chain.
- A `map` over a slice, a range or `copied` items, given by value to a function that only steps its `impl Iterator` (`next`, `next_back`, a
  `for`), is taken apart: the copy takes what the chain walks and the closure as two parameters, and calls the closure where it steps
  (`World.call_stepped`, `step_apart`). The closure is a real one then, so it may share cells.
- An iterator of iterators given to a function copied per type of its items, `f(x.iter().map(|y| y.iter().map(..)))`, is a list of
  cursors, and the copy is named by what they yield (`lower_chain_items`). Closures that do more than read are a gap.
- A string's `chars`, `char_indices` and `bytes` are the text and how far into it the next item starts, so `as_str` reads what is left.
  Its `split`s and `lines` are the list of their pieces.
- An adapter that runs no code (`chain`, `copied`, `flatten`, `rev`, `skip`, `take`, `drain`) held in a field is the list of what it yields.
- A `Chars`, `CharIndices` or `Bytes` held in a field or handed on is `rt.Chars` and its like: the text and the position.
- A `chain` with a side that has no positions and runs code is stepped: each such side an object, the first to its end and then the second.
- A local closure that answers one chain, and is only called where it stands, is not lifted: each call writes the chain there.
- A chain or range made where it is lent (`f(&mut s.chars())`) is held in a local first. A range local that is lent is an object too.
- Passed by `&mut`, it is the struct as `mut`. A chain kept in a local and lent so is an object from its `let`, whatever it runs, as what the call takes is gone from it. A function taking `impl Iterator` or `I: Iterator` is copied for each such struct, by
  the copier of free functions (`emit/type_copies.blood`).
- An iterator of the program's own lent to a `&mut impl Iterator` parameter, `next_start(self)`, is stepped where it is: the function is copied
  for its type (`World.steps_given`).
- An adapter may name a function of the program instead of writing a closure, as `map(Tag::new)`: it captures nothing.
- `Box<dyn Iterator<Item = X>>` is one enum for each `X` (`emit/iter.blood`), declared in the root module with a variant for the object
  of each chain boxed as one, and a `next` that hands on to it. No variant holds a view: an object has its own list of what is left of its
  source and copies of its captures, so one enum serves chains that borrow in Rust and chains that own. A boxed chain that no object can be
  made of, or one that owns items with drop work, is a gap.
- So far (`emit/iter_object.blood`): a chain held in a local, stepped with `next` there or in a closure, or walked by `for` over
  `by_ref`, or given to an `impl Iterator` or `I: Iterator` parameter of a function, which is then copied for that struct, also where a local kept the chain until the call. Stepped chains that only a list and a position are needed for stay as above.

## Spans: a list lent into a struct that moves

Built (`emit/lent.blood`) for a plain struct whose owned data is its own or of a struct it holds, and
that a signature puts in another type. Gaps: a pattern that binds such a field, writing one, a generic
struct or enum, and a view in one struct with the owned data in the one around it.

A field `&'a [T]`, `T` a number of a layout Rust fixes (later a struct C can lay out), stays a Blood view
where Blood takes it. Blood (0.0.22) moves a struct that holds only views, but refuses to move one that holds
both a view and owned heap data, itself or in a field, through a generic function or `Vec.push`
(`BorrowedReturn`; `struct Record { name: str  packed: [u8] }` is enough). So only the slice fields of such a
struct change, and only where a value of it goes where Blood refuses it (into a `Vec`, `Option`, map or other
value that outlives the statement, out through `unwrap` or another generic by value, or moved into what a
function answers). There the field is a span in the whole program: `rt.Slice`,
an address and a length. Reading it gives a view of the memory itself (`rt.view`), a part of it
(`rec.packed[2..]`) is another view, lent on as any other, and a copy of the struct copies two numbers. The bytes are never
copied instead: a parser would pay for its whole input at every record. A span is `Copy` and compares
nothing of its own; where Rust compares the slices, the contents are compared. Reading takes `std.Unsafe`
and `rt.Mem`, which no function can grant itself, so a derived trait that would read one (`Debug`, `==`),
whose method must stay pure to stay in its trait, is a gap, as is a derived trait that
would look at the two numbers. `&str` and `Option<&[T]>` fields stay what they are now.

Rust has proved that the list outlives the span and is not changed meanwhile. The translator adds two
things (`emit/lent.blood`, `lent_as_it_lies`, which `as_ptr` of a parameter uses too):

- the list is lent **as it lies**: a heap list (`Vec`, `Box<[T]>`) that is a local or a field, a fixed array
  that is a local, a part of either, a `&[T]` field, or
  a parameter that every reached caller lends as it lies (a fixed point over the call graph). Never a copy
  the translator made (out of a slot, cell, handle or `dyn`, or a temporary), and not an array field, which
  lies in its owner and moves with it. Anything else is a gap that names the place;
- Blood does not free the list after its last visible use: `defer rt.keep(list)` in the function that owns
  it, as for `as_ptr`. Rust moves no owner while it is lent, and moving a `Vec` leaves its buffer where it is.

## A trait method given a view by value

Blood refuses every call of a trait method that takes a struct with a view in a field by `move`, whatever the
argument is, as `tracing_subscriber`'s `Context` (`Option<view S>`) is given to every method of `Layer`. Such a
parameter is a read one in the trait and its impls, and a body that gives it on clones it first. Passing it on
from there to a plain function that takes it by value is refused by `blood check`.

## Statics with atomics

Such a static is one value that never moves, is never copied and is never freed. It is a field of the generated
`Sites` layer, its atomics inline as `std.sync.Atomic`, which changes through a read borrow. A layer may not
lend its state as a return value, so a call that takes the static runs in a closure the layer lends it to
(`Sites.with_NAME({ s => .. })`), and the answer comes out through a local. The same is done for a call that takes a
part of the static (`wait(&STATS.waits)`, a closure too), and for a read of a plain field of it, which is copied out. A `let` that borrows a part (`let st = &STATS[site]`) only names it: the index is worked out there, and each use of the name is written where the static is lent. So it is with `&STATIC` whole, and with what walks an array of one: a `for` over it or its `iter`, with `enumerate` or not, and `any`, `all`, `for_each`, `map(..).sum()` or `map(..).collect()` into a `Vec` on that, which become a loop that counts, as does a `for` over such an array `zip`ped, on either side, with something that has positions. An array of atomics in C storage is walked the same way, each name standing for an index of it. A `for` over a list written in place of `&` such statics or their parts, alone or in tuples, writes its body once for each element, with the name standing for that one. Any
other use of the static is a gap. A lock inside takes its slot from the `Cells` service as the layer starts, so
the function that makes the starting value and the layer both need `Cells`, and `Sites` is not shareable then. A static that holds a `Cell` or a `RefCell` is not one of these.

What refers to such a static as `dyn` needs only to tell it from the others: the enum has a variant without a value
for each such static, and no variant that holds the struct, since a copy of its atomics would be another
object. So a `dyn` method of one answers only what nothing changes (a `&'static` it holds), read from a value
made as the static starts; others are gaps. A `const` may not hold an atomic, so the static is written as the
function that makes its starting value.

The `&'static` fields of these structs, and of whatever those references lead to, hold the value itself: Blood keeps
no view in a constant, and nothing changes what they lead to. Two statics that name each other, as a callsite
and its metadata do, meet at the variant. A C callback reaches one held by `Globals`, `Cells` (above) or `Sites`,
whose values `main` publishes the same way, shared and without a lock, since only their atomics change; other
programs keep them in the layer itself. The locks and atomic cells among them are made as `main` publishes, after
the states they are made with. The layers of channels, threads and rings take such a box too (`ChansState`,
`ThreadsState`, `RingsState`), and `main` puts theirs up first; the spawner's channels go up so too, so that what a
callback spawns reaches the starter.

A struct with atomics of which a reference is kept (in a field for good, in an `AtomicPtr`, or answered by a function), as
`tracing`'s `DefaultCallsite` is, is held another way. Its atomics are `rt.Atom` cells (see Atomic fields), which
every copy of the struct reaches, so its static is a value made on first use in `Globals`, as a `LazyLock` is,
and whoever holds the reference holds a copy, also the one a function answers of an element of an array of them, or of a static made of locks. A trait's method without parameters that answers such a static answers the value, and one that hands that on as a `&dyn Trait` in every implementation answers the `dyn`. Any initialiser will do, since it runs. A `dyn` of one is still the
variant without a value, which makes or reads that value, so its methods answer everything; those that have to
leave their trait for it do. A `const` may not call that function, so a `static` or `const` that holds a plain
reference to such a static is refused by `blood check`. A type with a `const` of its own, a `repr` or anything
else that changes is not held this way.

An `AtomicPtr` is an atomic of the address. The address of such a static is that of its first atomic's cell:
`&raw` of it notes the value in a map in `Globals`, one per struct, and reading through a pointer to that struct
looks it up there, so a value made at run time is found as a static is. A `*const dyn` of one is that address
from the start, made by the enum's `address_of`, which panics for a variant that holds a plain value.

## Atomic fields

Blood has no second name for one of its atomics, so a struct holding one could not be read out of a slot without
losing what is written to it. A direct atomic field of a struct is therefore `rt.Atom`, a cell in C memory, which
every copy of the struct reaches. Rust's atomics are not `Clone`, so each copy is one the translator made of the
same value. A new cell is made only where Rust makes a new atomic: where one is put into its struct (also by a
derived `Default`, then a function `T.default()` with `needs`). Calls on the field are C's atomics on the address
(`rt.Mem`, sequentially consistent, which is at least what was asked for); borrowing or moving the field itself is a
gap. Cells are never freed. An `Arc` or `Rc` of an atomic alone is such a cell too, with no slot: `clone` copies the address, and
reaching through it other than to call on it, counting or unwrapping it are gaps. A struct that the
initializer of a `static` or `const` can lay out, or that a `const fn` makes and that holds a reference (what a
callsite inside a function starts from), or that a `static` or `const` written inside a function of its own crate names (read off the text, as rustdoc lists none), keeps `std.sync.Atomic`, as does one with a `repr`; atomics in a `Vec` or an array, and `Cell`s, are as before. But a struct one of whose atomic fields the crate that declares it takes from a `static` to give away (`wait(&STATS.waits)`) has cells for its atomic fields, which the `Sites` layer makes as it starts, so that the layer needs `rt.Mem`; not where a constant or a `const fn` makes the struct too. A `const` of an atomic is a function, a new atomic at each use. A struct whose only shared state is such
fields needs no slot behind an `Arc`: each holder has its own copy. What a `static` holds behind an `Arc` is made as the program runs, so it has such cells too. Whether a type of the program shares state is read off its fields, never off its name. Blood copies a borrowed enum to match on it, so a `&self` method of a `dyn` one of whose values keeps an atomic or a `Cell` in place, as an array of atomics, is a gap. Four threads doing ten million `fetch_add` each
on one `Arc` took 0.45 to 0.61 s, against 0.41 to 0.55 s in Rust.

A `&AtomicX` that a function takes or answers, or that a field holds, is an `rt.Atom` too, so that one
function serves wherever the atomic is. The address is made where Rust borrows the atomic to give it away:
a field's cell; a static's place in C storage, or an element's there, with its bound checked; the place behind
a raw pointer or `from_ptr`; and, for a local, a cell made with it and freed where its scope ends, which Rust's
borrows keep every holder within. A method on a borrowed atomic that is not given away stays on the atomic
itself, so a list of atomics is walked as before. Gaps: an element of a `Vec` or a local array given away (they
have no address), a field of a struct that keeps `std.sync.Atomic`, an atomic made where it is lent, a local that is also moved or changed through `&mut`, and a
reference handed to what takes the atomic itself, as a generic parameter.

A `&STATIC` of an atomic that is kept as a value (in a tuple, a list or an array literal, in `Some`, `Ok` or `Err`, or
as what an `if`, a `match` or a `let` answers) is that address too, and every `&AtomicX` in the body that keeps it, and
in the closures written there, is then typed `rt.Atom`. So is a `&s.hits` kept like that, of a field
that has a cell of its own. A call on the static itself stays as it is. A list element or
a field without a cell that would need the same type there is a named gap.

A `fmt` or `Default` impl that needs effects, as one that reads or makes such a cell does, leaves its trait like a
method of the program's traits: it is a plain `T.fmt_debug` or `T.default`, derived `Debug` included, and calls that
know the type reach it. Formatting what holds a shared atomic or a counted `Arc` therefore calls methods of the
type and no helper with a `Debug` bound, and reads the slot or the cell as it goes. A generic type has the function too,
with its parameters as the function's own.
A call through `T: Debug` or `dyn Debug` of a moved impl stops the program or is refused by `blood check`.

Blood keeps its traits pure: neither a trait method nor an impl of one can declare `needs`, and no body of a pure method
reaches a service (0.0.23 refuses a `provide` of an extern service in it, a default layer, and a forward to a function
with `needs`). So what leaves its trait is every method whose body needs one: a program trait's to `Type.method`,
`Debug`, `Display` and `Pointer` to a function of the type, `Default` likewise. What stays a gap: such a call on a type
parameter that no copy was made for, and `Eq`, `Ord` and `Hash` with effects.

## Where a call was made

A `#[track_caller]` function that takes nothing and answers a `&'static Location` can only ask where it was called,
so each call of it is written as that place, a `rt.Location` (`emit/effects.blood`), and so is `Location::caller()`
elsewhere. In a longer `#[track_caller]` function it is a gap. A call a macro made is where the macro was invoked,
which the dump does not say: the source is lexed up to what the caller wrote into the macro, and the one `path!`
group open there is the invocation. No such thing written, more than one group open, or no source at hand: a gap.

## Shared cells

The slab of each type of content lies in a box of its own (`std.hot`), made as the program starts (`cells_open`) and ended with
it (`cells_close`). The program has a constant for each, a `rt.CellKind`, named by the last parts of the type and numbered where
two come to the same (`cell_labels`); the operations are its methods in `runtime/cell_kinds.blood`: `CELL_Vec_str.borrow_mut(h)`.
A content that is not `Storable`, as a reference or a closure, has no box and no service of its own: `Slab` demands `Storable`, so it is refused.
The `Cells` service only says which box is which, so every function near a cell needs the same service and names in its own
body the types it uses. Before, the service had each operation on each type, and Blood checks a function against all that a
service it needs can reach: on a server of 269 contents and 874 operations the check passed 10 GB, and takes 5 now. An operation
takes the slab out of its box, runs the method of `Slab<T>` of that name and puts it back; another thread asks again meanwhile,
after a hundred tries with a pause. It costs about 16 ns more than a lock around the slab did, a third. A content that holds a
reference or a closure is not `Storable`: Blood refuses it, as it did in the service.

A value that changes while shared has one slot in the slab of its type. A handle is the slot's index, and
Blood copies it freely: only Rust's own `clone` of an `Rc` or `Arc` counts up, and only where Rust drops an
owner (the `Drop` rewrite) counts down. A writing guard is `rt.Lease` with the value taken out of the slot,
put back where Rust drops the guard, on every way out; finding the slot empty panics. A reading guard is a
copy, counted so that a writer panics. A temporary guard is named by a body pass around the chain that uses
it (or the whole `match` or `if let`), so it ends there and not at the end of the statement: a second
conflicting borrow later in that statement goes through here and panics in Rust. A guard that a `let`
borrows from (`let t = &mut *rc.borrow_mut();`, a `ref mut` pattern) is instead named before that `let` and
lives as long as the block, as in Rust, so a second borrow meanwhile panics. A `&mut` that would leave a
temporary guard any other way, as in a tuple, is a gap: it would write to a copy. A `Mutex` is taken the same
way, but where the slot is held it waits, pausing between tries, since another thread may hold it; one that
locks what it already holds waits for ever, as in Rust. A `RwLock` is read as `RefCell::borrow` is and
written as a `Mutex` is taken, waiting likewise. A lock that one value owns is released when
that value ends, so what holds one has drop work: an `Arc` of it is counted, and one of a generic type is
handled by a handle, whose users are copied per type. Where the drop cannot be placed, the gap says that a
lock's slot nobody frees is why; `into_iter().map(Mutex::into_inner).collect()` into a `Vec` ends each. A
derived `Default` of what holds one is a reported gap.

A struct that owns a `RefCell` (the row above) is ended and cloned by the same rules. Gaps: a clone or a
copy of it that is not by its derived `Clone` or through a `Vec` or `Option`, an enum variant that owns one
being cloned; a `RefCell` of a type parameter, of an enum, of a generic struct that derives `Default`, or
of a struct that derives a comparison or `Hash` stays as it was.

A function that makes, reads or sets a `OnceLock` of a type parameter is copied per type, as one that takes a lock
is. A function that answers a reference into a `OnceLock`, where Blood writes it as a view, is a gap: what is read
from the slot is a copy. What a function answers of a `static` it makes once there,
`get_or_init` or a `LazyLock`, also as `Option<&T>` by `as_ref` or `as_deref` or as the slice of a list, is such a copy and its head says `T` or `Vec<T>`.

A trait's method that answers the value itself, since copies of it reach the same cells (`own_celled_answers`), is
answered so by each implementation, and a function or a `deref` that only hands that value on, as a default instance
kept in a `Lazy` is, answers it too (`World.answers_value`). A `Deref` of a type with parameters is copied per type.
Given as a function pointer that lends, such a function is a gap: a `fn` that answers a view has nowhere to keep the copy.

A `Condvar` is a slot holding who waits, each by a ticket drawn while the lock is still held. `wait` lets
the lock go, pauses until the ticket is woken and takes the lock again. Nothing else wakes a waiter, which
std allows and `parking_lot` promises, and `notify_one` wakes the longest waiting. A timed wait gives its ticket up when the time is out, and one that
finds it already taken was woken. `wait_while` is that plain wait for as long as its closure says so.
The closure gets the guarded value taken out of the guard, and it goes back afterwards, since Blood has no `&mut`.

A `Weak` of a cell counts apart, and the slot is free once neither count holds it. A value that itself holds
a `Cell` or an atomic is never copied out of its slot, since the copy would lose what is written to it: a
`Mutex` of one works, its value taken and put back, and `RefCell::borrow` of one is a reported gap. So are
comparing values that hold handles (Rust compares what they lead to), and `get_mut` and `make_mut`.

A copy of a handle that is not counted frees the slot early. So a generic function that clones a value of its
parameter (`find_cloners`) is copied per type when the type holds a handle; a clone passed as a function is counted
where it is written; and `cloned` on an iterator over handles, and a default method of a trait that clones for
an `impl` over one, are gaps.

Blood takes no type with a `Cell` or an atomic in place where a parameter is bounded by `std.Clone`, so a
generic function given one is copied per type. Of those that store their parameter, only the ones whose bound
names such a type, as `P: Borrow<Parser>`, keep a body for that.

## Generics

Type parameters stay type parameters. Each is bound by `std.Clone`, which every Blood type has, so a
body can copy out of a borrow wherever Rust moved or copied. `Copy`, `Eq`, `Ord`, `Hash`, `Debug`
and `Default` bounds become the `std` ones; a `Copy` bound also decides between a copy and a move.
Other standard bounds are left off, and a call of one of their methods is reported at the call.
A parameter bounded only to be walked (`IntoIterator<Item = X>`, `Iterator`) is a `Vec<X>` or a cursor,
and one bounded by `Into<X>` of a number, a `String` or an `Option` of a `Copy` type is that `X`; each
caller makes one of what it has.
`where` clauses are merged into the parameter list, those of a method on its `impl`'s parameters
and on associated types included, `impl Trait` arguments become named parameters,
type aliases are expanded, `Infallible` as an argument of a type or a trait or in a tuple is the runtime's, also where a dump spells it `!`,
`PhantomData` is `()`, and a call spells its type arguments only when no
parameter's type settles them.

Blood counts a copy of a parameter's value as borrowed, since the parameter may stand for a type with a view, so it
can be neither changed nor answered. A parameter that is given only types that own all they reach also says
`std.Storable`, and then can (`emit/storable.blood`). That is worked out over the whole program: each call, each
spelled type and each block's associated types note what they give, a caller's own parameter included, and the
bound is written at the end. A type not known to own its parts leaves it off, which `blood check` then refuses.

An `impl` whose type does not name a parameter its trait does, as `impl<T> Visit<T> for Total`, is
written at the trait's default for it, since Blood has nothing that binds one. Where an associated
type names it, as `impl<E> IntoDeserializer<E> for String` has `type Deserializer =
StringDeserializer<E>`, no default stands for every caller: the methods are generic functions, which
a call whose types are known reaches. So are those of a block for a reference that names no parameter,
as serde's for `&str` and `&[u8]`, whose value is the reference (`known_ref`).

### Const generics

Blood has none, so an item that takes them is written once for each set of values: `Name<4>` is
`Name_4`, its methods are `Name_4.method`, and `total::<3>` is `total_3`. Type parameters stay
parameters. A copy's bodies are the generic ones with the values put in, types included.

Translating a crate only asks for copies, for the values its types and calls name. Once every crate is
translated, the copies are made and translated in rounds, since they may ask for more, up to a limit
past which it is a gap. A type's copy brings the standard traits it implements, which nothing calls by
name. An item counts as translated when all its copies are; one that nothing gives values is listed
as never used and is in no total; the program's own, and under `--all` every crate's, are named on a
line of their own. One that a function with a gap names, or another never given values, is not unused:
it is left, and its line says why; so is a method of a trait of std, which is called through the
trait. One named only by functions translated whole, or by a static or constant, which is worked out
while translating, is in no total and on no line, as is one the runtime stands in for
(`Program.never_asked`).

An `impl` of one of the program's traits for such a type is copied with the type. A length or argument
that a declaration names by a constant of its own module takes that constant's value. The default of a
const parameter is the constant of the module of the type, whatever a module that leaves the argument out
calls by that name; `impl Id` is the block of that one type.

An `impl` of a program trait for `[T; N]` is written once for each length that a struct's bounded
parameter, or a spelled type argument, is given (`SmallVec<[u8; 4]>` asks for `Array` at 4), or a call
of the trait's method is on (`key.zeroize()`). An array that Rust makes a slice of for an `impl` for `[T]`,
as subtle's `ConstantTimeEq`, is passed as `[..]`.

Reported: a value written as any other expression in a declaration (`[u8; N * 2]`), and a trait that
itself takes const generics.

### Copies for types

A function, method, struct or impl stays generic wherever Blood can say it. Where it cannot, the item
is copied for the types the program gives it, with the machinery of the const generics: requests,
rounds and names. A type parameter a function is copied for is gone from the copy, so every call in it
on that type is direct and every drop known.

So far that is a function or method that collects into a type parameter, makes or takes a lock of one (its cell is of the type, so
`lock<T>(m: &Mutex<T>)` and the methods of a `Tracked<T>` around a `RwLock<T>` are copied), calls a generic trait method, or one of `std::io`'s, on one of its type parameters, or
hands one to a function that does (`emit/type_copies.blood`), and a function that passes a variable
of a `Copy` parameter to a method that takes `self`, which Blood allows only of a `move` parameter. Its
other parameters stay. A call that
gives the parameters types asks for the copy. The name says the types, `parse_u8_str`: each kind
of type says how many follow it, and a type name that two types go by is spelled in full. A generic
trait method is copied as a plain function of its type. An item counts once, when all its copies
translate; one that nothing gives types counts neither way. Growth without end stops at a limit of
rounds and is a gap.

What a default method needs, its callers need too, another default among them. A trait's generic
default method is such a function for each implementation that takes it, where it
needs types: the `impl` writes nothing for it, and one that nothing calls is listed as never used. A
pointer to a parameter's value that is read as one of the program's structs needs the type as well.

Where the type given has its head but not its arguments (`Wrap<O>`, in a generic impl or its default
methods), the head says which implementations the calls reach, and the copy is generic over the
arguments, with the bounds the caller has on them. An associated type the caller's head has a
parameter for (`A::Store` as `A_Store`) is such an argument.

Reported: a call that gives such a parameter a closure, or a bare parameter from a generic impl, which
is not yet copied.

An `impl` of a program trait over its type's parameters (`impl<T> Value for DisplayValue<T>`) with a method that sees
a value naming one as `dyn Debug` or `dyn Display` is written once for each type given (`emit/trait_calls.blood`): the
enum needs a variant per type. Any expression holding such a type asks for its copy, and types Blood spells alike share
one. A use of a type no copy is written for, as one that only generic code ever holds, is refused by `blood check`.

An `impl` with a method that needs one of the type's parameters, as a function that is copied does, is written once per
type the same way, but only where the block translated as it is written fails for at least half its methods
(`Program.block_needs`), so that
what translates so stays, and its trait has no generic method, whose copies the block's copy would lose. Where no type
given has a copy that can be written, or none is given, it is written as it stands.

A reference Blood spells as a view makes a copy of its own (`Limiter<&Parser>` beside `Limiter<Parser>`). Blood loads no
`impl` whose target has a view among its arguments, so that block is written without one: its methods, the trait's
defaults too, are functions of the type (`World.left_out_method` names them), and a function given such a type is
copied for it, which drops its bound on the trait. A `dyn` of such a type, or one held in a generic struct that
bounds it, is a gap.

**A generic type with drop work** is ended by the drop made for its arguments, so a generic function that owns a
value of one, as a parameter or a local, is copied for the parameters its arguments name, whether or not those
have drop work themselves.

**Drops in generic code.** What ends a value depends on its type, and Blood has nothing that would say
so for a parameter. So a generic function is left generic only if it is a *keeper*: it hands on every
value of a parameter's type it comes to own, or never owns one (`emit/drop_ends.blood`); what it drops of
other types is the same whatever the argument. A call that gives any other generic function a type with
drop work goes to a copy for the types with drop work, where the drops are placed as in any function;
the calls in the copy ask for further copies the same way. Callers that give no such type keep the
generic function. A call that cannot name such a type, as from generic code or with a closure among
the parameters to be copied, is a reported gap. A drop function handed in as an argument would need the
same knowledge at every caller and change every signature on the way, so it is not used.

A method of a trait of the program owns what it is given, like any other function of the program's. Given a
type argument with drop work (`Take<Noisy>`, `Module<Button>`), only a body written for concrete types knows
to end it, so the call translates when every `impl` of the method has no type parameter or only hands such a
value on. A default counts where its body only hands on every value of a parameter's type it comes to own, its
`Self` among them, as `Cast::upcast` of `glib` does: the object moves through, neither dropped nor counted twice.

A value of a generic type that is dropped from outside has a drop function for its arguments, written
where they are known (`Guard.dispose_u64`): what its fields hold depends on them. Inside generic code
this is a gap.

`let x;` of a type with drop work holds a placeholder of the type until it is written, with its flag down:
nothing is dropped by the first write or on a path without one. A guard's placeholder is never put back.
A type with no default is
a gap.

**What a pattern leaves of a temporary.** A temporary with drop work is held by a `let` where Rust ends it
(`emit/temporary.blood`). So is a guard that `?` takes out of a `try_borrow_mut()` or `try_lock()` and that is used where it stands, as in `cell.try_borrow_mut().ok()?.take()`. What an `if let` or `let ... else` does not take is dropped before its `else`, so
the `else` starts by dropping it (before 2024 an `if let` keeps it to the end). A `for` over items with
drop work that names none of them (`for _ in`) binds each, so it ends with its turn of the loop.
No lock is poisoned here, so `if let Ok(g) = m.lock() { g } else { .. }` and the `match` of that shape are
read as `m.lock().unwrap()`, for `read` and `write` too (`never_poisoned`). Any other `if let Ok(g) = m.lock()`
binds `g` to that and runs its block.
Each operand of `&&` and `||` ends its own temporaries before the next runs, as Rust does; a `let` in a
chain does not.
A `match` whose arms take nothing with drop work of such a scrutinee matches it where it lies and ends it after: an arm
that takes a value without drop work by value, as `Err(e) => e` of a `String`, copies it out first (`World.ends_after`).
`let x = { let n = …; &mut Thing::new(n) }` keeps the temporary as long as `x`: the block's `let`s, where they
bind nothing with drop work, are written before the outer one. With one that does, it is a gap.

**Calls that hand a value on.** A call of std's that is given a value with drop work by value is a gap
unless every such value is known to stay owned. `map`, `and_then`, `map_err` and the like take one with a
closure or one of the program's functions, whose body ends it; not with std's own function handed on as
a value (`.map(drop)`), which nothing would see end it. A list's `extend` from another list or array and
a `VecDeque`'s pushes and pops only move items; a `VecDeque` is ended from the front.
A call also passes where it only lends through a `&mut` (`Write`, a map's `get_mut`) or where what it
could throw away has no drop work (`or_default` with such a key, `is_some_and` with a closure). The
translation of `Result::ok`, `err` and `Option::filter` ends what it throws away. A map is ended by
removing each key, a `BTreeMap` in the order of its keys; its `Keys`, `Values` and `Range` only borrow.
A `for` that takes items with drop work (a list, array, deque or a list's `drain`) is written as a loop that
pops them off a queue held by a local, so that however it is left the items not reached end with that local,
in order, as they do with Rust's iterator.
A chain that passes every item on ends none, and what `filter` refuses ends there: `partition`, `for_each`
and `collect` into a list, over `map`, `filter`,
`filter_map`, `inspect` and `enumerate` with closures of the program.

**A value bound after its `let`.** Blood has no local without a value. A `let x;` with drop work that one
`match` later binds, in its only arm that goes on (`parenthesized!` of `syn`), becomes the `let`: the `match`
answers `x` beside what it answered (`emit/temporary.blood`). Any other late binding with drop work is a gap. A field
with drop work moves out of its value where no other part of the value has drop work.

**A local taken on only some paths.** A `match` or `if let` that takes a whole local by its pattern takes a
copy where another way drops the local, and lowers the flag only in the arm that took it. With a guarded arm that
takes, over an enum other than `Option`, that is a gap: Blood lends what such an arm binds.

**Let chains.** `if a && let p = x` without an `else`, where `p` takes a value with drop work, is written as one
`if` inside the other, so that each `let` follows the rules of a lone `if let`.

### Traits

- Methods are called through the trait, `Shape.area(x)`; a dot call is ambiguous when names are shared.
- A struct or enum that keeps a value of an associated type of its parameter (`bits: T::Bits`) takes
  that type as a further parameter too, with derives or without, and every mention fills it in.
- An associated type is a further parameter of the trait (`trait Shape<Unit>`), and a function
  bounded by the trait declares one too (`<S: Shape<S_Unit>, S_Unit>`). Its calls spell it, because
  Blood does not work it out from `S`. Blood takes no bound on a trait's parameter, so an associated
  type of one that the trait's signatures name (`C::Error` of `Verify<C: Fallible>`) is a further
  parameter too. A call that may reach a generic `impl` of such a trait is reported: Blood cannot infer it.
- Where a function's bound fixes an associated type (`R: Reader<Offset = O>`), its body writes `O`
  for `R::Offset`: the head has no parameter for it.
- A generic associated type whose value names its own parameter (`type Arr<T> = [T; 4]`) is a gap:
  the struct that keeps one does not keep what it is applied to.
- An associated constant is a function without parameters, `Shape.SIDES<S>()`.
- A trait with parameters cannot hold a function that neither takes nor returns `Self` or them:
  those, and its constants, are in a second trait, `ShapeStatic`, bounded and implemented with it.
- A function that takes the trait's parameters but not `Self` is called with `Self` written, `Shape.make<S>(x)`: a type
  implements a trait once in Blood, whatever its arguments are.
- Supertraits are listed beside the trait in each bound.
- A default method is written out in every `impl` that does not override it, with `Self` made
  concrete: Blood lets a trait's own body call no other trait on `Self`.
  The trait's parameters and associated types are what the `impl` gives it, in the closures too. An
  associated type the block's bounds fix (`F::Error` with `F: Parser<I, Error = E>`) is the fixed type.
- A trait method declares `from { params }` only for a result holding a reference. A type an
  implementer chooses, returned by value, is owned: a body that reads it out of `self` clones it. Where it
  shares a lifetime with a parameter, as `Self::Reader<'a>` or `Box<dyn Reader + 'a>` with `input: &'a [u8]`,
  it borrows from that one, whichever implementer answers (`World.from_row`). A generic function that answers
  such a type of a parameter of its own, `C::Reader<'a>`, is refused by Blood, and so is a method that changes
  itself on a `dyn` whose value holds a view.
- A value of an implementer's type passed by value is `move`d, or cloned where Rust copies it. Of a
  type parameter it goes through `rt.owned`: Blood counts what `clone` answers there as borrowed.

A method that needs effects is left out too, since Blood keeps traits pure (`emit/unlisted.blood`): when
any implementation needs a service, each type has the method as a plain `Type.method` with `needs`, a call
on a known type goes there and a call on `dyn` to `DynTrait.method`. Ending a `Box<dyn Trait>` counts as well: what the
enum's `dispose` needs is noted before the methods are chosen. A `dispose` whose `Drop` has no translation is a
stub that stops, as any function that calls what is not there (`World.glue_stub`). Which methods move shows only with
the whole call graph, so calls and methods are written both ways.

A call on a type parameter reaches a moved method only from a copy of the caller for its types (as for
`std::io` below), and copies are chosen before the effects are known. So they are estimated first
(`emit/output.blood`): one pass over every body marks what reaches a std path or an expression the emitter
answers with a `needs`, or a trait method that some implementation of is marked, to a fixed point. A generic
caller of a marked method is copied for its types; where no implementation is marked nothing is copied. A copy
too many translates the same. A method the estimate missed stays a gap, never a wrong answer, and
`translate` names those, so that the table of paths can be mended.

A function that ends as a stub still calls what it calls: the copies its body needs are asked for from the dump
(`World.asked_by`), since little or nothing of it was written, so that what they cannot say is a gap and not
counted as never used.

The methods of an `impl` for a tuple, an array or a slice are functions of their own (no type of Blood has their
name), and one that calls a trait method needing effects on an element type is copied per type like any other
function. The call is
routed to the copy for the Rust types it names (`World.copied_run_method`), so two impls whose types Blood reads as
one, as of `u64` and `NonZeroU64`, stay two functions; a request for a copy carries the NonZero mark for the same.

A generic call whose type argument has two impls that are one type here is refused only where the callee can run one
of them: not where no call or closure of its body is given the parameter and nothing is made a `dyn` there, as
serde's `visit_none` (`World.runs_nothing_of`). Elsewhere it goes to a copy of the callee for that type
(`World.copied_for_hidden`): `char` and `u32` have one impl of zerovec's `AsULE` here, and in the copy the bound is
gone and the methods are the functions of the impl set apart. So are a function named as a value and `==` of a generic
type whose own `eq` asks such a trait. Where no copy can stand for it (a `dyn`, a default method that formats its
type, a comparison within an `Option` or a derived one, a std trait but `PartialEq` written by hand over such a
bound) it is a gap, never the other type's impl. An impl set apart because it gives its trait another type than
the first one for the same type (`AsPrimitive<f32>` of `u8` beside that for `u32`) is hidden from a bound the same way. A trait of the program implemented for such a generic type is written per type once one
is asked for that the bound hides (`Program.find_hiding_blocks`), as `ZeroFrom` for `CodePointTrie<u32>`; else as it stands. Only
a trait of the program counts as such a bound, and neither a second impl of the trait for the type nor a trait with effects is written so:
a call would name a copy that nothing writes.

A function that hands on what a call lends, but answers a value itself, takes a copy of it (`World.owned_tail`): a `Default` of a
reference that calls another function, and the `&T` of a generic one given a type that is a value behind a reference. Only
where the body is that call alone.

A derived `==` of a struct without parameters whose field names a type that is not translated, as one over a generic union,
stops with that said (`World.equal_field`): there is no `Eq` to call. The type itself is the gap that is counted.

A holder of views of bytes handed back to its owner field by field has its views assigned last (`back_by_field`):
Blood refuses to overwrite one while the holder that carried it is still read.

A copy binds the associated types of the types it is for, those of the program's traits by their impls and
`IntoIterator::Item` of a list, slice or array, lent as it is, by the type itself. A parameter that a program trait
bounding a copied one takes as its argument (`T` of `X: Ops<T>`) is bound too, by what the call names.

`Default` is a trait of Blood's too, and needs no second trait: one that needs effects, written by hand or derived for a struct
that holds a lock, is the plain function `Type.default`, which a call spells the same way (`tests/cases/default_effects.rs`). A
derive that reaches such a field is written out, so that it passes the effects on. `T::default()` on a type parameter does not
reach it, so a function with the bound that is given such a type is copied for it (`World.loud_default`,
`tests/cases/default_asked_by_a_parameter.rs`); given any other type it stays the one generic function.

The formatting traits cannot do this, since formatting is reached through them: an effect in `fmt` stays a gap.

A trait method with type parameters of its own is left out of the trait, which Blood allows no such
method. Each implementation has it as a generic function of its type, `Type.method<W>`, defaults
included; a call that knows the type reaches it there. Such a call on a type parameter is a gap.
Where more than one block could give a type a function of that name, the trait goes into it
(`Type.Trait_method`), then what sets the blocks' types apart (`Type.Trait_method_array_u8_2`). A
primitive's is the plain function `u8_method` in the module of the `impl`: `u8.method` would be one
name for the whole package. Tuples, arrays, slices, `()` and `str` are named so too (`tuple_method`).

An `impl` Blood cannot hold beside another (a second one of a trait for what it has as one type, as
`Pow<u16>` beside `Pow<u8>` for `u64`, or one for a reference) has its methods as plain functions, and
a call whose types are known goes to its own (`emit/generic_types.blood`). So are the methods of an `impl`
with a parameter its type does not say (`impl<D> Dispatch<WlSurface, D> for CompositorState`), since
Blood takes an impl's parameters from the type alone; only where no method of the trait takes a
receiver. A trait's one impl for text, written for `&str`, is an `impl` for `str`, which a generic caller finds. Where one for `str` or `String` stands beside it, a generic caller given a `&str` is copied for it as for `char` (`World.beside_text`). Two parameters `impl Trait` of one bound are told apart by a number in the head and in the body (`number_alike`, `alike_numbers`). Of several for `&str`, the one over itself (`Offset<&str> for &str`) is that `impl`, so a bound `I: Offset<I>` finds it (winnow's `Location`). rustix's `Arg` is the exception: its impls for the kinds of text read alike, and the first is the `impl` for `str` that stands for all of them.
So is a trait's one impl for a slice, written for `&[T]` over any `T`, an `impl` for `[T]`; of several, as
`Offset for &[T]` beside `Offset<Checkpoint>`, the one whose arguments are the slice itself. The
others stay gaps, since Blood has one impl of a trait for a slice, and so does every block where one
is for `&mut [T]`.

Pointers to different things are one type in Blood (`*mut GList`, `*mut GSList`), and Blood has one impl of
a trait for a `Self`. Where a blanket of a trait has other pointers for arguments than a block (glib's
`ToGlibContainerFromSlice`), every block with a pointer argument is plain functions, the blankets too, and
a call that names the arguments goes to the one written for them: the blocks differ in what they free.
A bound naming one (`T: FromHeld<*mut List>`) asks what that blanket asks of its `Self`. Gaps: a call
through a parameter that does not say which pointer, and a sibling that cannot be plain functions (a
generic method, no body), which then has no impl and no copy. A blanket for `*const` that only forwards to
its `*mut` sibling is left out first and counts as no sibling.

A block for a slice of one element type (`impl<'a> ReadRef<'a> for &'a [u8]`) stays plain functions, which a
`&[u8; 3]` reaches too, and a call whose types are known names them. Where a bound asks for the trait
(`R: ReadRef`) and it is the only block for a slice, an `impl` for `[u8]` is written beside them whose methods
only call them. Blood moves no view into a `move this: Self`, so where no other block of the trait has
anything to give, the trait and every block take `this: Self`, and a generic function passes the value itself.
Not written: a trait with parameters or associated types, and one beside another block for a slice.

An `impl` with a parameter only the trait's arguments say, whose methods take a receiver (winnow's
`ContainsToken<C1> for RangeInclusive<C2>`, and its tuples), is plain functions too
(`World.apart_by_argument`): a call says every parameter. A generic caller finds no `impl` there, so a
function with a bound on such a trait is copied per type (`World.bounded_apart`), and each copy names
the function it reaches. So is every layer of `tower` (`impl<S> Layer<S> for TimeoutLayer`), whose associated type is
read by the arguments of the bound too (`World.associated_by`): in a `Stack`, `Outer: Layer<Inner::Service>` is over what
the inner layer makes. Not handled: such a trait with generic methods.
So is a block whose trait puts a value of its own parameter in what a `&mut` lends (tokio-stream's
`FromStreamPriv<T> for Vec<T>`, `fills_from_argument`): only a function can say that the value is `std.Storable`.

A `where` on a type of the program, `Inner<A, A::Item>: Trait`, asks `A` for what the one impl of `Trait` for `Inner` asks
of its parameters (`krate.take_over_bounds`), since Blood bounds parameters alone. Where that impl is for `Flat<F, F::Ok>` and this type
holds a `Flat<A, B>`, `B` is what `A` says `Ok` is: `A: Fut<Ok = B>`. The trait asked for may only stand below the
one that has the type, as `Done: Steps`, and `Flat<Map<S, F>, U>` says of `F` what it answers (`says_type`). `<Flat<S, U> as Steps>::Item` is
what that impl binds, in a body too (`World.name_projections`). Where the trait above is of another crate, the one other impl for `Inner`
says the type (`said_beside`). `where Self: Trait` of an impl for a type of the program asks the same way (`read_of_self`). Where the impl a call relies on was itself refused, the call is a gap that names it (`Impls.lacks`, an asked name
that begins with `?`); no case shows that yet.

A blanket `impl<M: Bound> Trait for M` of the program with a method of its own is written once for each
struct without parameters that satisfies the bounds, as an `impl` of its own (`emit/trait_calls.blood`,
tracing-subscriber's `FormatFields`). A method of it with type parameters of its own (digest's
`Digest::digest`) is copied for each type it is called on and what it is given (`World.of_blanket`).
A primitive or text that satisfies them is asked the same way, as toml_write's `ToTomlValue` over
`WriteTomlValue`. One bounded by its own trait is for a `Box<M>` or an `Arc<M>` and is not written.
A second parameter that a bound fixes by an associated type (`P: Typed<Value = T>`, clap's
`AnyValueParser`) is filled in per struct, one with arguments included.
Its constants are copied with it, and a blanket of nothing else (der's `FixedTag` over `Sequence`) is one too. Where
a constant of the trait is read or a method called on a type with arguments (`Vec<Pair>`), the copy for that type is
asked for there (`World.ask_blanket`), and so is what a bound asks of a type with arguments, down to what those hold (`World.ask_bounds`). A copied method is called by its full name: Blood finds one by `.` only in
the module that declares the type.
A trait method that names a type written once per set of arguments over `Self` (`fn check(serial: &Serial<Self>)`) has no
signature the trait can say: each block has it as a function of its own, called where the type is known, and its place in
the `impl` panics (`World.signs_copy`). In a blanket (`impl<T: Future> MaybeTimeout<T> for T`) that
function is a copy each call asks for, and no `impl` that is written for a type has it. An `eq` over all that converts to the type is Blood's own `eq` with the type itself
on the right (`itself_compared`); a comparison with anything else is a gap.

A default method whose `where` asks another trait of the program's of `Self` (der's `fn header(&self) where Self: Tagged`)
is a function with that type for a parameter, `EncodeValue_header<Of: EncodeValue + Tagged>` (`Program.free_defaults`): a
type that has the trait need not have the other. One that an implementation writes itself stays in the trait.

A type of the program named as a number type of Blood, half's `f16`, is written `f16_` (`type_word`); its `Debug`
says the name Rust has.

A trait whose only blankets are over std's traits (toml_write's `impl<W: fmt::Write> TomlWrite for W`) gets
no `impl` for any type, its methods being plain functions per type, so a generic function is not bounded
by it; it keeps the supertraits' bounds.

A method that takes `&mut self` and, by value, an argument of its trait's type parameter that some
implementation puts into itself (winnow's `Accumulate::accumulate`) takes `self` by value and answers
it, since Blood lets no view be kept through a `mut` parameter. The form is chosen from all its
implementations in the program, and a call is `list = Accumulate.accumulate(move list, value)`, the
other arguments run first. A receiver that cannot be moved out of its place (an element, a capture)
is a gap, and so is `dyn` of such a trait. Not handled: a method that also answers something.

The bytes of a text that a `&[u8]` field keeps (anstream's `StrippedStr`, `Input::new` of regex-automata)
are lent by the text itself (`text_bytes`): Blood takes a `str` for a `[u8]` parameter without a copy,
where `std.bytes.of_str` makes a list of its own.
A struct with a derived `Default` has such a field as a `Vec` of its own: it takes a copy when it is made and at
each narrowing (`tests/cases/bytes_kept_and_narrowed`).

Smaller rules, each with a case. A type inside a module named by a keyword is found without the `r#` rustc prints
(`module_named_by_keyword`). An impl a derive writes inside a function is that of the trait whose methods it has, and
an `impl` line above it counts only where its trait declares the method (`json_from_slice`). A lookup trait such as
indexmap's `Equivalent` is written for a type only if it is compared (`borrowed_key`). An impl for `Infallible` names
that type, also as an associated type (`infallible_as_its_own_type`). A constant list of other constant lists is
written out (`const_list_of_named_lists`). A copy into a part of a list has the start of the part and what it measures
worked out ahead (`chunks_of_a_known_size`). Counted gaps: `Debug` of a client, pool, `Parts` or join handle, which in
Rust shows what the library keeps inside (`axum_form_gaps`, `debug_of_a_join_handle`); a `fmt::Write` whose `write_str`
needs effects, called through the trait (`write_char_by_pointer`); reaching into a `RefCell` held by a `task_local!`
(`tokio_task_local_cell`); an address asked of a generic struct (`address_of_generic_atomics`).

A `write_char` that a writer of the program has of its own is called by its name, and by `write!` for a plain `{}` of a
`char` (`char_shown_to_a_writer_of_chars`). Known difference: what a width pads with, the `{:?}` of a `char` and what a
`Display` or `Debug` of the program gives to `f.write_char` reach the writer by `write_str`, as part of the whole text.
It is the same text unless that `write_char` writes something else than `write_str` would, or counts its calls.

What a reference reaches that Blood cannot lend. Gaps: a `&mut` parameter a trait method answers back
(`AsLockedWrite`), and a reference to a type parameter answered by a method of a pattern binding
(`AutoStream::as_inner`).
A bound Blood cannot solve for `PhantomData`, which is `()` (`DeserializeSeed`, whose methods are all
generic), is left off the functions that ask it.
Where a function's answer borrows, `as_bytes` of a parameter's text is the text itself, which Blood
lends as bytes (winnow's `AsBytes`), and a parameter's part handed on to such an answer is not copied.

A map asked by what its keys borrow as. `impl<Q: Eq, K: Borrow<Q>> Tr<K> for Q` whose one method
compares `self` with `key.borrow()` (indexmap's `Equivalent`) is written as concrete impls, Blood taking
one impl of a trait for a type, which also bounds a parameter `K: Eq` that a function hands on as both `Q` and `K` (`bound_by_lookup`): `Tr<T> for str` and `Tr<T> for T` for the program's type `T` that is
`Borrow<str>`, one that a field keys a map by first, or `Tr<str> for str` where there is none (a second such
type is a gap, unless only the first keys a map), and each integer
and `bool` for itself, as is a type of the program that keys a map in a field and borrows as nothing else
(`asked_by_themselves`). `T`'s `Hash` is the borrowed text's, as `Borrow` promises, or a lookup would miss.
A method's `where String: Borrow<Q>` makes `Q` a `String`, converted by its callers. Not handled: `Comparable`,
and such a key no field names.

Reported, not translated: other blanket impls, and impls for references or second ones with parameters,
constants or generic methods (unless a second one translates to the same code as the first).
Blood itself refuses a generic `impl` whose method stores a type parameter into `Self`.

`dyn Trait` is `DynTrait`, declared beside the trait with a variant for each implementing type, so calls
and generic functions reach it as any other implementer. A `&mut self` method takes the value out of
its variant and puts it back, and a borrowed result is cloned. The enum holds its value: a `&T` seen as
`&dyn Trait` is a copy, refused if `T` can change through a shared borrow, and `&mut T` as `&mut dyn` is
refused except as an argument of the program's own function, where the enum takes the value for the call
and hands it back after. A `Vec` or an `Option` of one of the program's types and `()` with a block of
their own get a variant like a primitive. Also reported: traits with parameters (lifetimes are none) or constants, functions without `self`, `Self` in a
signature, and methods lending `&mut`. A primitive, `str` or `String` with a block of its own gets a
variant when something is turned into the `dyn` from it; `usize` and `u64` are one type to Blood, as are
`String` and `str`, so only the first block of each pair is written. Where the other translates to the same code
(compared while the trait's crate is open) the first stands for it and its variant holds either; otherwise it is
reported, and so is seeing its type as `dyn`. `*const T` and `*mut T` are one type too: their blocks are one where
all they write is the same, generic methods included (their names apart); where not, a call of a generic
method for either is a gap. A blanket
`impl for &T` that hands every method on is dropped. Generic implementers and other non-struct, non-enum ones are left out of the
enum, and seeing one as `dyn` is reported.

A method that in every implementation answers a `&dyn Trait` of a value written there, which Rust keeps as a constant,
answers the `DynTrait` itself (`own_dyn_answers`). A variant for a type whose name begins with `_` begins with `Of_`:
Blood reads `Enum._Name(x)` as no constructor (`as_variant`).

A `&mut self` method called through a `dyn` enum whose answer truly borrows from `self`, as where a
caller writes through it, is a named gap: not a copy, and a trait with a single implementer gets no
form of its own until a program needs one.

A trait whose one method writes into a `Formatter`, implemented over every implementer of another
trait (serde's `Expected` over `Visitor`), is not an `impl` in Blood. A call on a covered type goes to
the other trait's method, and seeing such a value as `dyn` keeps what it writes, rendered then, in a
`Rendered(str)` variant: nothing else can be asked of it. An `impl Display for dyn Trait` that only
calls that method is found by its body.

### A blanket over what converts

Blood has one `impl` of a trait per type, whatever the trait's arguments (`overlapping_impl`), so clap's
`impl<I: Into<Str>> IntoResettable<Str> for I`, one of several such blankets, cannot be written for `str`. It is written
at the calls instead (`emit/blankets.blood`): where an `impl Tr<X>` parameter is given such a type, it is given what the
method answers, `Resettable::Value(x.into())`, which has `Tr<X>` itself. So is a type whose impl of `Tr<X>` is set apart,
with a call of that impl. This is the same program only where all of these hold, and each other case is a named gap:

- the trait has one method, taking `self` by value, and the answered type has an impl of it whose body answers `self`;
- the parameter is an `impl Tr<X>` with no other bound, and the callee's only use of it is as the receiver of that method;
- the callee calls the method before anything else runs, and no later argument of the call does anything, so converting at
  the call moves nothing that can be seen;
- the impl is the one rustc resolved: one that names the type before the blanket, of which coherence leaves at most one.

A blanket for every type that is its trait's only impl and whose one method does nothing but call another trait's method
with what it is given (aws-smithy-runtime-api's `IntoShared` over `FromUnshared`, as `Into` is over `From`) is not written:
each call of it, and each time it is handed on as a value, is read as the call it makes, before what is reached and what is
copied is asked (`Program.read_through_blankets`). A caller of a method set apart needs the copies that method needs
(`World.apart_reached`). In a copy, `TypeId::of::<A>() == TypeId::of::<B>()` of two known types is decided, and only the way
it goes is written (`decide_types`).

A trait of constants alone for `&str` or `&[u8]` is an `impl` for `str` or `[u8]` where each other block for what Blood
has as that type, as the one for `String`, says the same (`World.lent_constants`), and `impl<T: Tagged> Tagged for &T`
that hands each constant on is the one of `T` (`World.hands_constants_on`).

A trait with an associated type that is bound by a trait with associated types of its own (`type BufferKind: Kind`) has
those as parameters too (`Core<BufferKind, BufferKind_Pos>`, `Program.nested_types`), and a struct that keeps one adds it
(`Buffer<K, K_Pos>`). A default of `K::Pos` is written where its trait bounds it by `Default` (`World.item_defaults`).
A conversion whose source or answer alone names an associated type (`From<&Managed<P>> for Lent<P::T>`) is copied for its
own parameters (`World.said_apart`), and found by what it converts from where its answer has lost them
(`World.said_by_source`).
What a function pointer lends as a `&mut` list is copied where it is only read as a slice, since Blood takes the slice for a second use of the argument; a list with cells there is a gap.
A function pointer kept as a number calls the closures that are written: one whose function is a stub is left out, its
number stays (`World.closures_gone`).
A generic struct's callback that takes `&mut` of a parameter is a number for every type, and so is each beside it that
names one (`Program.number_callbacks`); an impl for `Impl<M, HashMap<K, V>>` that calls one is copied per type
(`World.calls_back_over_parts`).
An impl block whose parameter is bounded by one trait twice, as `N: IsLess<U8> + IsLess<U16>`, is written for each type that
is asked for alone (`Program.find_type_blocks`). A trait that says nothing and has a blanket is one of `()` as well, which
stands for each number of `typenum`. A constant of `&[u8]` that the block for `Vec<T>` says otherwise is written where it is
read (`World.lent_const`). A `TryFrom` or `From` of an array of any length has a function for each length, `try_from_of_2`.
A derived order over a field that is a view is written out (`World.writes_order`).

A blanket impl for references to a wrapper of its parameter, whose method only calls a method of the parameter's trait, is
written at the calls too: clap's `value_parser!` picks a parser for a type by how deep the reference is that it calls on,
and Blood has no references to tell them by. The receiver is dropped, so it must be one that does nothing.

The method of such a trait hands `self` back in the answer's own impl, so its row is `from { this }`.

### Std traits written by hand

`PartialEq` of a type with itself, `Ord` and `Hash` are Blood's `std.Eq`, `std.Ord` and `std.Hash`, so
operators, maps, sorts and derives run them. A `hash` folds what it feeds its hasher into the number
Blood asks for. `PartialOrd` without `Ord`, `PartialEq` with another type, `TryFrom`, `AsRef`, `Borrow`, `RangeBounds`, `FromStr`, `Index`, `Hasher` (its own `write_u8` and kin come to `write`), `Sum`, `Product` and the
optional methods of `Iterator` are functions that the calls name, `parse` among them.
A `clone` that only rebuilds `self` from clones of its parts is Blood's own, which cannot be overridden;
any other is reported.

## Crates

The translator takes a crate with its dependencies and writes one package. Each build of a crate is one
namespace, its key: the crate's name, or `name_2` for a second build of the same name. Crates are read
dependencies first.

The package is that of the program, whatever order the list has (`crates.lead`): the crate no other needs that is a
program, or the one `--program` names, and else the library asked for. Its modules lie at the top as in the Rust source,
its root in `main.blood`. The library of the same Cargo package lies beside them, its root in `lib.blood`, and the
package has its name; a program that shares that name has the namespace `name_main`. Another program of the Cargo package
is under `bin`, and a crate of the user's own from another Cargo package, as those of a workspace, under `crates`
(`crates.placed`): one that came neither from the registry nor from a repository, so a copy kept in the user's tree counts
as theirs. Every other crate is under `extern-crates`. Where two modules would share a file, the program's is under `main`
(`migrate.file_of`).

The runtime is the namespace `rt`, or `rt_2` where a crate or a module of one is named so, since Blood looks below the
current namespace first (`migrate.runtime_space`); a local called `rt` is numbered, as one named like a crate is. It lies
in `rt/`, a file for each subject as `runtime/` has them, with the C it is built from and what the translator makes of
the program's own C (`rt/bc_native.blood`, `rt/statics.c`). Only the items something
needs are written (`migrate.needed`): one that is named, a method that is called, an `impl` for a type that is needed, and
what these name in turn. Names are compared as words, so an item may stay that nothing calls; one that is missing is
refused by `blood check`. The C goes whole. `main` provides only what the program needs (`migrate.provide_needed`): the
services in the rows of what it calls, and what the layers of these lie on; the host it always provides. While a program is translated the runtime goes by `KEY.rt`, `KEY` being the root crate's,
and is given its name as the files are written, in code and not in what a string says (`migrate.respaced`). Not so where
the root crate has a module `rt` of its own, whose path that is too: there the runtime keeps `KEY.rt`.

An item's identity is its key and definition path, which is what DefIds and rustdoc's `paths` print (the
crate hash in a DefId tells two builds apart). Types, constructors and patterns in a dump are printed by a
path the item is reachable at instead; `crates.blood` follows those through `use` items and the direct
dependencies. That path starts with the crate's own name even where the program gave the crate another, so of two
versions of one crate it is the one the program knows by that name, and the other for what only the other has. In a
body that uses the same type of both, the renamed one's is taken for the first's. A `use` of an item of `std`, as a crate that offers `Arc` under a path of its own has, leads to the
standard type, which is then read as it would be under its own path; a glob of a `std` module says nothing, since
rustdoc does not list what it holds. A path that matches nothing stays as written and becomes a gap.

### What of a dependency is translated

Only what the program reaches (`emit/reach.blood`); `--all` translates the whole of every crate. A function that only copies are written of,
as Blood cannot say it generically, is counted as never used where none asks for one and nothing names it. A
crate that no crate of the program depends on, directly or through others, as what only a build script
uses, is not read at all and is reported as left out. A
crate is a dependency where its root is in Cargo's registry or a repository; the crate asked for never
is, and nor is another crate of the workspace. All of those are roots, and so is what C or the linker
can call.

A word wakes only what the crate saying it could name: an `impl` waiting for a trait or a type of a
crate hears its name only from that crate and those that depend on it, directly or through others, and a
function reached by its name alone only from its own crate and those. `std`'s names are anyone's.

The edges are read from the dumps before anything is translated, so that a gap cuts nothing off: every
path a body names and every word of the types in it. A function of its own is reached where a reached
body names it. An `impl` of a trait is reached as a whole, where its trait is named (a trait of another
crate, std's included, always counts) and its type is (every `Drop` is reached). A path into an
inherent block that no body was claimed for reaches every inherent function of that name in the crate the
path names, which is the crate of the block's type: a call into a crate that is replaced, as `lock_api`,
wakes nothing elsewhere. `--why PATH` (also of `tools/whole`) prints the chain that reached each item
whose name holds `PATH`, and `@all` every item. A body of a dependency that no function claims, as a
derived impl's, is read only once its type is named; the field types of every type with derives are named,
since its derived impls need theirs. Where this is not
sure the item is reached, and what it left out wrongly `blood check` reports as an unbound name: there
is never a stub for it. Types, traits, constants and statics are all written.

Of a path into `std`, `core` or `alloc` only the last part is a word, and it is std's: it wakes nothing a
crate of the list defines, so `std::slice::IterMut` leaves a dependency's own `IterMut` alone. Between
two crates of the list the last name still decides.

A default method of a dependency's trait is left out until a reached body names it, which a call on a
type, through a bound or through `dyn` all do: the trait does not declare it and no `impl` is given a
copy, and neither are its overrides. One that an `impl` of the program overrides stays.

What a dependency has left out is neither done nor a gap. Each such crate has its own line, `NAME: N
items the program does not reach`, beside the one for items never used with concrete types. Nothing
of the program's own leaves the count.

A method that a derive or macro of a mapped library writes for one of its marker traits (`zerocopy`,
`rkyv`, `slotmap`, `bytemuck`, `bytecheck`) is not written, since the runtime stands in for the crate:
it is in the crate's total, neither translated nor a gap, on a `stands NAME: ..` line and counted as
`N the runtime stands in for`. Every use of such a trait is translated through the runtime or is a gap
where it stands, a call through the trait's bound among them. One written by hand is a gap, since the
runtime cannot know what it does (`emit/reach.blood`). A function of the program that only hands what it
is given to the runtime, whose every call is read as the runtime's, counts as translated. Where a count
falls short and no line says why, the report adds one that calls it a fault of the translator.

`http`, where the program does not translate it itself, is mapped: `Method`, `HeaderName`, `HeaderValue`, `HeaderMap`,
`StatusCode` and `Uri` are those of `runtime/httptypes.blood` and `runtime/uri.blood`, which every program has. Each refuses what `http` refuses, a map
names without case and in `http`'s order, and their `Display` and `Debug` are `http`'s. `Request<T>` and `Response<T>` are made by
`new` or their builders (which keep the first wrong thing given and answer it at `body`); what they hold is a field of the
runtime's struct, so `headers_mut` and its kin are that place (`lower_messages`). `into_parts` and `from_parts` go through `request::Parts` and
`response::Parts`, and `Uri::from_static`, `parse` and a builder make a target or refuse it with `http`'s words; `authority` and `path_and_query` are made as they are asked for. A map of other values than `http`'s own is `HeaderMapOf<T>`, in the same order; of values that are dropped it is a gap. An iterator over a map that is kept, as in a field, is a cursor over a list made at once (`http_settled`), and `extend` adds pairs, or puts what another map was taken apart into in the place of what is there. A map's `iter`, `keys`, `values` and the map
itself, lent or taken apart, are walked as lists made at once. `==` and `!=` of a value or a name with a text are the runtime's. Reported: a `Uri` put together from parts, its `scheme` and `port` (`scheme_str` and `port_u16` are there), an `Authority` or `PathAndQuery` parsed, `iter_mut` and `values_mut`,
`entry`, indexing, `version` and `Extensions`. A literal given as the body loses its type, which
`blood check` refuses.

`http` 0.2 is a crate of its own beside `http` 1, whatever a program calls either: its types are known as `http_02::Uri` and so on, by the version in
the manifest (`mapped_key`, `see_mapped`), so that a `From` for each stays two. They are the same structs of the runtime, but where the versions
answer differently a helper ending in `_02` does (`http_helper`): 0.2 refuses what is not ASCII in a target, and `#`, `$`, `%`, `&` and `'` in a
method; it takes `"` in a header's name, and any text without control characters as a value given as text. Its status is `StatusCode02`, which knows
no reason for 103 and 425. Its `HeaderMap` answers as that of 1 does, and it has no `QUERY`. Within `http` 1 the runtime goes by the minor version
(`HTTP_ONE`, `http_minor`): targets that are not ASCII came with 1.3, the methods' other characters and the reason of 425 with 1.2, that of 103 with 1.4,
`QUERY` as a safe method with 1.5, and refusing a header's value that is not ASCII with 1.6. Not told: 1.3.0 to 1.4.1 take the character DEL in
a target. Its `Extensions` are those of 1, and its `Debug` of them only their name. Reported: its `Request`, `Response` and their builders, any `http`
before 0.2, and a type that a crate names only as `http::` where both versions are equally near to it. Not told: a header's name with a `"` given
to a map as text.

### Matching bodies to items

The JSON names an impl block by an id and the dump by its place in the source, `{impl#4}`. `emit/join.blood` pairs whole blocks: a block's
bodies belong to the item block whose names, signatures, `Self` type, lines and literal constants all agree. Where two blocks fit equally
well, the items stay gaps, except for `fmt` blocks on one type, which both sides number in source order,
and items whose candidate bodies are all one and the same code, any of which is right (`pair_alike`). Blocks alike in all but the bounds of their methods, as the `per_t` of time-core's units, are told apart
by what a body needs: it is that of the one block whose bounds do not contradict it (`pair_named`).

rustdoc leaves some blocks out altogether: an external trait's for a type alias, and those inside a body. `emit/unlisted.blood` reads such a
block off its bodies: the trait and lifetimes off the `impl` line above them, `Self` off the signatures, the associated types off the
methods' signatures against the trait's, and the associated constants off their own bodies. A block with no body, one a macro fills in, one
generic over more than lifetimes and one of a generic trait are not read, and neither is one whose associated type no signature names; a use
of such an impl is a gap or fails `blood check`.

What a function body declares, rustdoc does not list (`emit/hidden.blood`). A type's fields, and an enum's variants by number, are
read off the expressions and patterns that build and match it; the variants are called `V0`, `V1`, since their names are only in
the source. Where a macro wrote an `impl` there, no `impl` line says its trait: its methods are those of the one trait whose method
names, required methods and parameter counts they fit, with that trait's signatures; where more than one trait fits, the block stays out.

An `impl` of a trait of the program's for `&mut X`, where `X` has none of its own, is the impl for `X` (`krate.onto_referent`).

## Spawned threads

`thread::spawn` and `Builder::spawn` outlive their caller, which Blood's tasks cannot. A program that spawns runs its `main` inside one
scope with a starter task (`emit/spawn.blood`). `spawn` puts a variant of the generated `Spawned` enum, one for each closure or function
spawned, on a channel, and the starter forks a task for it. The closure's captures move in, and it ends those with drop work as it ends its
parameters. A `JoinHandle` is the thread's number and a slot for its result. The process ends when Rust's `main` returns, whatever still
runs.

`thread::scope` is a Blood `scope`: `Scope::spawn` forks in it (as does `Builder::spawn_scoped`, with its name), the closure borrowing what it captures, and the scope joins on the way
out. A scoped thread that changes a local it borrows, a scope passed on to another function and a `return` out of the scope are gaps.

- A thread is a task of `PoolTasks`, which runs as many at once as there are cores. One that waits here (`join`, `sleep`) hands its turn
  on, so many may wait.
- Known difference: the pool has at most max(256, 16 per processor) OS threads, a waiting task keeps one, and what is queued behind
  them never runs. Rust has no such limit. Once 200 threads are in flight a watchdog (`memory.c`) ends a program in which one has
  waited five seconds for a turn while nothing began, ended or ran, and says so; `Builder::spawn` answers Rust's `Err` when the
  pool is full. One that spins without sleeping, or blocks inside C, keeps its
  turn: with every core held by such a thread, the others do not run. Blood offers no thread of its own to give it.
- A pool thread is reused, so a new Rust thread gets its own id and its thread-locals start over, and the old ones come back when it ends
  (a task may be run inside another on one OS thread).
- A panic ends the program. In Rust it ends the thread, and `join` answers `Err`: `Panicked` is that error's type, never made.
- What the thread reaches is a `shareable` service.
- `park`, `unpark` and `park_timeout` look and sleep in turns. `catch_unwind` answers `Ok` of what its closure returns, or the program ends.
- Gaps: a closure over a value that changes in place without a shared handle, and a thread whose result has drop work.

## axum

`axum` is a mapped crate (`emit/web.blood`, `emit/http.blood`, `emit/axum_extract.blood`, `emit/axum_json.blood`): `hyper` and `tower` under it are hand-written futures, which have no
form here. `runtime/route.blood` matches paths by `matchit`'s rules, `runtime/axum.blood` is the `Router`, and
`runtime/serve.blood` speaks HTTP/1 as `hyper` does, one task polling all connections and a worker running each
handler. A handler is a number. Where a function is made one, its answering function is written (each extractor
in turn, then the answer as `IntoResponse` makes it), and `axum_dispatch` in the root module calls it.
**A panic in a request ends the whole program, unlike in Rust.** In a build with `panic=abort` it does in Rust too: there `tower-http`'s `CatchPanicLayer` catches nothing and is left out; in an unwinding build it is a gap. Mapped so far: `Router::new`, `route`, `merge`,
`nest`, `fallback`, `method_not_allowed_fallback`, `with_state`, `layer` of `from_fn` and `from_fn_with_state`; `get` and the other methods, `any`,
`MethodRouter::merge`, `fallback` and `layer`; `serve` of a router or of its `into_make_service` and `into_make_service_with_connect_info` (a `ConnectInfo` asked for is a gap), with
`tokio`'s `TcpListener::bind` and `local_addr`; handlers that are `async fn`s of the program, not generic,
taking `Path` of numbers, `bool`, texts or a tuple of them, `State`, `HeaderMap`, `Method`, `Uri`, `Extension`, an extractor of the
program, and last the body as a `String` or the `Request`; answers of `()`, texts,
bytes, `StatusCode`, `(StatusCode, T)`, `Result`, `Html`, `Json`, `Response` and the program's own `IntoResponse`. A
router given anything else is a gap with its whole function: no route is served without what was asked for it.
`Json(x)` as an answer is the bytes `serde_json::to_vec` of the program itself makes of `x`, or the 500 of `axum` with the error's text; `Json` as an
extractor of a handler is a gap: its rejection's text names the place in the value, which is not kept. An extractor of the program may
call `Json::<T>::from_request(request, state).await`: that is the `T` itself or an `rt.AxumJsonRejection`, which a `match` tells apart by its
four variants; what those carry, and `Display` and `body_text` of a rejection, are gaps. The content type is read by `mime`'s rules, before the
body. `Query::<T>::from_request_parts(parts, state).await` is
the same with `serde_urlencoded::from_str`, and its rejection has the one variant; `Query` as an extractor of a handler is a gap too. The pairs of
`form_urlencoded::parse` are read into a list at once.
`Multipart`, as a handler's last argument or by `Multipart::from_request`, is read by `multer`'s rules (`runtime/axum_body.blood`): `next_field`, and of a field `name`, `file_name`,
`content_type`, `headers`, `bytes` and `chunk`, which gives all of a part at once where it is there, and else what has come. A body that says it is over the limit, or that ended early within what is
read ahead (below), is an error before its first field, where Rust may hand on the fields that came before it. `Field::text` is a gap: a part may name any encoding.
`Form<T>` as a handler's last argument is `T` by `serde_urlencoded::from_bytes`, of the body or of a `GET`'s query, with `axum`'s refusals; their text begins with the field a value was wrong in, which is not
kept, so a `T` is a gap unless its `Deserialize` is derived and its fields are `String`s and `Option<String>`s, whose values are never wrong. An extractor generic over what it reads, `ApiJson<T>`, is copied for each type the handlers take.

A router keeps each state it is given once, and a handler's number says which one its route has. All states are
variants of the root's `AxumState`, so there is one kind of router. `State<T>` is a copy of the state per request,
counting up the handles in it, or what the program's `FromRef` takes of it. `MethodRouter::with_state` is a gap.

`Extensions` are a list in the request, the answer and their parts, of one enum the translator writes into the runtime, with a
variant for each type of the program that is inserted or asked for: `get` answers a copy, `insert` what stood there, `remove` what it
takes, and `extend` puts in each that the other holds. `Debug` of those of `http` 1 is a gap: from 1.4 on it names the types, in no order. A type
of a mapped crate is a gap, but for `MatchedPath`, which `axum_dispatch` puts there itself where the program asks for it, and so is one with drop work
or counted handles, which nothing would end. A function whose type parameter names what is kept is copied per type, and one that reads it so answers a value. `Extension<T>` with no `T` there answers the 500 of `axum` and its text.
An extractor of the program is its `from_request_parts`, or for a handler's last argument its `from_request`, called in turn
with the head; what it changes there is seen after it, and its rejection is answered as `IntoResponse` makes it. The state of
an `impl<S>` is the route's. An extractor that cannot be called stops the whole function that makes the route; a layer or
extractor with a gap in its body panics when it is reached, so no request passes it.

A route holds a chain of numbers: its handler, then each layer round it. `nest` adds a mark that strips its prefix, so what
is inside sees the path below it. The function `from_fn` is given takes extractors, the `Request` and `Next`; `Next` is a
function of the request, which runs the rest of the chain. The answer's body is held whole, and how a request's comes stands below. Gaps: any other
layer, `route_layer`, a middleware that is a closure over what is around it or takes its request by another type, and `from_fn_with_state` on a
`MethodRouter` (its state would have no router to be kept in).

`tower-http`'s `CorsLayer` on a `Router` (0.6.11's answers) is a reserved number in the chain and its settings a state of the
router. Mapped: `new`, `allow_origin` of an `AllowOrigin::list`, `any` or `exact`, a `HeaderValue` or `Any`, `allow_methods`,
`allow_headers` and `expose_headers` of an array, a list or `Any`, and `allow_credentials` of a `bool`. Every other setting,
a predicate or a mirrored origin among them, and the layer on a `MethodRouter`, is a gap. Every other layer of `tower-http`
is one too.

`DefaultBodyLimit` (`max`, `disable`) and `tower-http`'s `RequestBodyLimitLayer`, on a `Router` or a `MethodRouter`, are
numbers in the chain too, with the bytes where a handler has its state. The server routes a request by its head to learn
these limits: for an extractor the `DefaultBodyLimit` nearest the handler, 2 MiB with none, and for whoever reads the body the
least `RequestBodyLimitLayer`. A longer body is refused by the extractor that reads it, and a `content-length` over a
`RequestBodyLimitLayer` by the layer, as in Rust. A limit of 4 GiB or more is one byte less than that.

A `Body` is `rt.AxumBody` (`runtime/axum_body.blood`): what has come of it, and the right to read the rest. Under a limit of 2 MiB or
less the server reads a request whole before a worker has it, so a slow client costs no thread. Where a route takes more it reads
64 KiB ahead, and one byte over the limit where a client sends more than that; the rest the handler's own thread reads from the
socket, when and as far as it is asked for, so a route's own ceiling ends an upload that is still being sent. The server leaves that socket
alone until the request is answered. Then the right ends (a body carried off to another task reads as broken off), and the
connection is kept only if the body was read to its end. A handler that takes nothing of the body
is called without waiting for it, and what of it a client still sends is passed over, up to 64 KiB, before its next request. Differences: where the
handler does take it, a client that sends less than what is read ahead and then waits, without closing, is not answered, though a layer that refuses first or a
handler in Rust that needs no more would have; each long upload holds one of the threads that
`wire_workers` counts. `axum::body::to_bytes`, `Body::empty` and `Body::from` of a text, a `Vec`, a slice or `Bytes` are mapped; `Body::new` and
`Body::from_stream` are gaps. The `Debug` of the error of `to_bytes` is that of a client that stopped, for a broken chunk too.

The server reads requests strictly (`runtime/wirehead.blood`), so some that `axum::serve` takes are refused. It refuses
each of these with `400`, `content-length: 0` and `connection: close`, save the last:

| Request | `axum` answers | Ours answers |
| --- | --- | --- |
| `POST` with `Content-Length: 3`, then `Transfer-Encoding: chunked` and a chunked `abc` | `200`, `[abc]` | `400` |
| the same with `Transfer-Encoding` first | `200`, `[abc]` | `400` |
| lines ended by `\n` alone: `GET / HTTP/1.1\nhost: x\nconnection: close\n\n` | `200`, `root` | `400` |
| `CONNECT x:1 HTTP/1.1` | `404` | `400` |
| `POST` announcing a `Content-Length` over the route's limit and sending no body | nothing: it waits for the bytes | `413` at once, from a handler that reads the body |

## PostgreSQL

`sqlx` is a mapped crate over the system's libpq, 17 or later (`runtime/pg*.blood` and `sqlx`'s part of
`runtime/clients.c`), which go only into a package that calls it; the C declares what it uses of libpq, so building needs the library and no
header. A statement is prepared once a connection, by its SQL, 100 kept, and its values and columns cross in the binary form under
the types `sqlx` uses, so a column read as another type is `sqlx`'s error. What is waited for is the connection's socket. A pool is a
number, never freed: any use of any pool, and making one, closes what is past its idle limit or lifetime in all of them. Mapped so far:
`PgPool::connect`, `PgPoolOptions` (`max_connections`, `min_connections`, `acquire_timeout`, `idle_timeout`, `max_lifetime`,
`test_before_acquire`, `connect`, `connect_with`), `PgConnectOptions` read from a URL, the `PG*` variables and `.pgpass` as `sqlx`
reads them, `query`, `query_scalar`, `query_as` into tuples (decoded at the call, column by column) and into structs with a `FromRow` impl (a derived one, over every row type, is translated as a method over `PgRow`, `rename` and `flatten` included), `bind` of `bool`, the integers, floats, text, bytes, `uuid::Uuid`, `chrono`'s `DateTime<Utc>`, `NaiveDateTime` and `NaiveDate`, `Option`s and arrays of one dimension of these (of another crate's
type the program's translated copy gets `sqlx`'s impl, over the functions `sqlx` itself calls), `execute` and the
three fetches on a pool, also under `timeout`, `Row::get` and `try_get` by name or number, `rows_affected`, `close`, `is_closed`, `Error` and a database
error's `code`, `constraint` and message; `begin`, `commit`, `rollback`, a transaction inside a transaction (a savepoint), `acquire`, and
`PgConnection` as a parameter or an executor. A transaction or a connection of one's own is the number of a connection held, the depth
it was begun at and whether it gives the connection back; dropping it sends `ROLLBACK` (or the savepoint's) without waiting for the
answer. `migrate!` writes a `Migrator` out as `sqlx` does, and its `run` on a pool or a connection keeps `sqlx`'s own table, checksums and advisory lock
(also that a run that failed leaves the lock on its connection), so that either program goes on where the other stopped; `iter`,
`version_exists` and `MigrateError` are there, `undo`, `Migrator::new` and the setters are not. `begin`, `commit`, `acquire` and `run` under
`timeout` are not mapped. Differences: a pool's connections are closed when a pool is next used, not by a task in
the background; `PGSERVICE`, which `sqlx` ignores, is still read by libpq; `verify-ca` and `verify-full` are refused; the `Debug`
of an `Error` whose cause is another crate's stops the program; TLS is the system library's, not rustls; a query a `timeout`
ends has its connection closed, where `sqlx` gives it back and reads the answer away; a connection dropped with an answer still unread
is closed, where `sqlx` would keep it.

## Redis

`redis` is a mapped crate over the program's own reader and writer of RESP2 (`runtime/redis.blood`, no C library), which goes only into a
package that calls it. A `ConnectionManager` is a number, never freed: its URL and the connections no request is on. A request takes one,
or makes one, and gives it back only once every reply has been read, so no reply is read as another's; a connection something went wrong
on is closed, and no request is sent again. Mapped so far: `Client::open` of `redis://` and `redis+unix://`, `ConnectionManager::new`,
`cmd`, `pipe`, `atomic`, `ignore`, `arg` of text, the integers and `bool`, `query_async` into `()`, text, `i64`, `u64`, `bool`, `Option`,
`Vec` and pairs, the `get`, `set`, `set_ex`, `del`, `sadd`, `srem`, `smembers`, `scard`, `sismember`, `expire`, `exists`, `ttl`, `publish`
and `incr` of `AsyncCommands` and of a pipeline, a list of texts as an argument, `Script` with `key`, `arg` and `invoke_async` (sent as
`EVAL` with its source, where `redis` sends `EVALSHA` and loads it on a miss), and `RedisError`'s `Display` and `Debug`; anything else is reported. Differences: the errors' texts are not all
`redis`'s; TLS and RESP3 are not mapped; a `ConnectionManager` lasts as long as the program. `ConnectionManagerConfig`'s timeouts are
honoured, `redis`'s defaults (1 s to connect, 500 ms for a reply) included, and a connection whose reply timed out is kept, its late
reply read and left; a connect that fails is not tried again. `RedisError`'s `is_timeout`, `is_connection_dropped` and
`is_connection_refusal` answer.

## HTTP

`reqwest` is a mapped crate over the system's libcurl (`runtime/http.blood`, `runtime/clients.c`), which go only into a package that calls it;
`clients.c` declares what it uses of libcurl, so building needs the library and no header. A `Client` is its settings and a request is one
`curl_easy_perform`; its `async` and `blocking` calls are the same. Handles are pooled, so connections are kept, and each is used by one
thread at a time. Certificates are verified, redirects, `Referer`, proxies from the environment and URLs in errors are as `reqwest` has
them. Mapped: `new`, `builder` with `user_agent`, `timeout`, `connect_timeout`, `redirect` (`Policy::none`, `limited`) and `https_only`, `add_root_certificate`, `tls_certs_only`, `identity`, `danger_accept_invalid_certs` (`Certificate` and `Identity` from PEM or DER), `get`, `post`, `put`, `patch`, `delete`, `head`, `header`, `bearer_auth`, `request`, `headers` and the response's `headers` (the `http` crate is mapped onto `runtime/httptypes.blood`, which every program has), `query` and `form` of pairs of texts, `basic_auth`, `json` both ways (written out in the caller as `serde_json::to_vec` and `from_slice`, with `serde_json` given to the caller as a dependency; `is_decode`), `bytes` and `chunk` (which answers the whole body at once: where `reqwest` cuts it depends on the network),
`body`, `send`, `status`, `text`, `content_length`, `error_for_status`, the errors' `is_*`, `status` and `without_url`, and `StatusCode`'s
classes; anything else is reported, `json` among it. Differences: the response's body is read whole by `send`; an error's `Debug` has no
cause and its causes are libcurl's; TLS is the system library's, not rustls.

What `reqwest` is built with of `gzip`, `deflate`, `brotli` and `zstd` (`reqwest_codings`, from the features of its dump) a client asks
for and decodes, as `tower-http` does it for `reqwest`: `accept-encoding` is sent unless the request has one, an answer whose
`content-encoding` is exactly one that is on is decoded whether it was asked for or not, both that header and `content-length` are taken
out of it, and any other is left as it came. `gzip(bool)`, `no_gzip()` and their kin turn one on or off. libcurl's own decoding is
not used: it takes a body that is cut off for whole, and decodes what nobody asked for. `runtime/system.c` calls zlib, brotli and zstd by
name instead, the libraries libcurl has loaded; where one is missing the first request panics and names it, and so it does where two
versions of `reqwest` in one program differ in these features. Differences: the headers of a request stand in another order and case than
`hyper` writes them; `chunk` of a damaged body answers the error at once, where Rust may first give what could be read; and bytes behind the
end of a gzip, deflate or brotli body are left out, where Rust refuses them if they arrive in a later piece of the network's. From
0.13 on a body's error names its URL; that of `json` does not here, and with 0.12 beside 0.13 in one program both do.

## Async

A future does nothing until it is awaited, and runs once, so one awaited where it is made is what it runs: `f(x).await` is the call
`f(x)`, `async fn f(a) -> T` is `fn f(a) -> T` (its body is the block the Rust function only makes), an async block awaited where it is
written is that block, and `futures::executor::block_on` runs what it is given (`emit/tasks.blood`). Nothing is started early: a
future kept in a local to be awaited later, and an async closure, are reported; one kept in a type of the program's is described below.

**Futures polled by hand** (`emit/pins.blood`). A `Pin<P>` is its pointer `P`: `new`, `get_mut` and their kin are the value, `as_mut` a reborrow,
`set` an assignment, `as_pin_mut` `as_mut`. `Poll` and `Context` are declared as if the program had them, so patterns, `Debug` and copies are
those of any type; `Context` holds one `Waker`. `Future` is a trait of the program where the program implements it, with `poll` and
`Output`. A `Waker` is the enum over the program's `Wake`s, and where there is none a `Notify` of the runtime, which keeps a wake until it is
waited for. A `Context` is lent its waker, and ends none. `?` of a `Poll<Result<T, E>>` leaves with the error and hands `Pending` on. What `pin_project` makes of a pinned value, a struct or
an enum of borrows of its fields, is never made, as nothing may hold a `&mut`: a function that only takes a borrow apart into such a
struct is not written, nor is the struct where the two stand in a `const _`, `self.project().first` is `self.first`, and a `match` on a projection is one on the value (`World.projected`).
Reported: a projection used as a whole, a `RawWaker`, a `Wake` of a type with parameters.
A trait for `Pin<P>` of any `P: DerefMut` whose target has it, as `Stream`, is not written: a pin of a `T` calls the method of `T`
(`over_pins`). Where a pointer of the program has the trait itself, the block and each pin of such a pointer are gaps (`pins_apart`).

**`.await` of such a future** (`emit/futures.blood`) asks it in a loop: `Ready` ends the loop, and after a `Pending` the task sleeps outside any
lock until the waker is called (`rt.waker_new`, `rt.notify_wait`). A wake that comes while the future is asked is kept, and a waker that
nobody calls is waited for without end, as in Rust. Reported: one that a `timeout`, a `select!` or an `abort` can end.
Beside a `Wake` of the program the task's waker is the `Task` variant, so one place may hold either.

**What a closure given as a parameter answers, awaited by the function that calls it**, `F: FnOnce() -> Fut, Fut: Future<Output = T>` with
`f().await` in it, is the `T` (`Program.run_given_futures`): the function takes `f: () -> T`, and the closure at each call runs its own
future. That holds where the function does nothing else with `f` but hand it to one of its like or fill a `tokio` `OnceCell` by it, and
where every call gives it a closure written there. Reported: such a wait that a `timeout`, a `select!` or an `abort` may end, and a function
given by its name.

**A closure or an async block kept in a type of the program's** (`emit/polled.blood`), as in `Unfold<T, F, Fut>`: `F` is the stored `dyn Fn` enum
of the closure's signature, and `Fut` an `Option` of the enum of functions that run once and answer what the block does. A method that calls or
polls a value of such a parameter is copied per type. Polled, the block is taken out of its `Option`, runs to its end, waiting where it stands with
no lock of the runtime held, and the answer is `Ready`; a second poll panics as Rust's does. Never polled, it never runs, and dropping it ends what
it captured, in the order it was captured. So its `Pending` is never seen, which is right only for a `poll` that hands a `Pending` straight on
(`ready!`, `Pending => return Pending`, the answer itself, `map` of it). Where a kept block of the program has an `.await`, any other `poll` of a type
parameter, of a `dyn` or of what may hold such a block is a counted gap (`World.unhanded_polls`): a `select` or a `join` written by hand would run
its futures one after the other. Reported too: a closure that changes what it captured, unless it runs once, a signature that names a type
parameter, a call of an `async fn` that is kept, and an `.await` of a kept block that a `timeout`, a `select!` or an `abort` can end.

**A channel read by a `poll`** (`emit/futures.blood`), as `self.inner.poll_recv(cx)` in tokio-stream's `ReceiverStream`, waits where it stands as a
kept block does and is `Ready` with what `recv` answers, so the same rule holds: a `Pending` has to be handed straight on. In a function
with such a `poll`, any other `poll` that is not handed on, one with a `Context` made there, and a waker kept there are counted gaps: what waits
would not hear of them. A method that receives a value of a type parameter is copied per type, since a channel's messages lie in a slab per type.
`poll_next` on a `&mut S` is that of `S` where the impl for `&mut S` only pins and hands on, as futures-core's.

**A `dyn` trait with an associated type said**, as `Pin<Box<dyn Stream<Item = T> + Send>>`, is an enum of its own for each type said
(`emit/dyn.blood`), with a variant for each type made into it, the per-type copies of `Unfold`, `Once` and `Chain` among them. Where one of
these needs effects for a method, the method leaves the trait and is a function that asks each variant. A trait that extends another and
names its type, `impl<T: Stream> StreamExt for T {}`, has it as a parameter, and its methods are copied for the type they are called on;
`I::Item` and `I::IntoIter` of an iterator of std are written out in a copy.
A method of such an extension that only hands its arguments on to the type's own trait, as `poll_unpin` does with
`Pin::new(self).poll(cx)`, is that trait's method where it is called on a type parameter (`World.extensions_handing_on`,
`emit/pins.blood`); any other one called there, in a function that is not copied per type, is a named gap.

**A boxed `dyn Future<Output = T>` kept in a field** (`emit/futures.blood`), as in `NowOrLater<T, BoxFuture<T>>`, is such an enum of the
program's `Future`, one per `T`: a variant for each future with a `poll` of its own that is made into it, and one for async blocks. That
one holds a struct `Later_h..`, declared with the trait (`declare_later`), around the `Option` a kept block is, and its `poll` runs the block. An
async block given to a function that boxes its parameter as `dyn Future`, itself or by one it calls, is kept as well
(`World.boxes_future`). A `Vec`'s allocator is no part of the enum's name, as rustdoc does not say it. Reported: an async block made into a
`dyn Future` whose `T` only a body or a type parameter says, and what is reported of any kept block.

`x.project_replace(new)` is `mem::replace(x, new)`, whose arms first end what was pinned and then take the other fields
(`World.lower_replaced`); the guards that `pin-project-lite` writes for it are left out where nothing else asks for them. `mem::replace` of a
type of the program is `std.mem.replace` where all its parameters own what they are given in the whole program, else the old value is
copied out (`World.stored_or_copied`). A future that keeps a `&mut` and is awaited where it is made, `stream.next().await`, is never made: its
`poll` is written at the `.await` (`World.lent_future`). Reported: one kept in a local, or whose `poll` does more than ask what it keeps.

A future run within a guard, as tracing's `f(x).instrument(span)`, a struct of a future and a value whose `poll` only takes a guard of the value
and hands the poll on, is never made either where it is awaited at once (`Program.find_guarded`, by what the bodies do, not by name). The `.await`
is the guard, the future's own `.await` and the guard's end (`World.lower_guarded`), then the guard once more where the type's `drop` takes one to
end the future. What `pin_project!` writes for the type goes with it. A wait holds the thread here, so the guard is taken once and not
at each poll: a subscriber sees one enter where Rust's may show several. Reported: one that a `timeout`, a `select!` or an `abort` can end, one given
a `&mut` that has to be worked out first. One kept in a local or spawned is a type as any other.

A method that answers `Pin<Box<dyn Future<Output = T>>>`, as `async_trait` writes an `async fn` of a trait, is read as that
`async fn`: its signature answers `T` and its body is the block it boxes. So is one a trait declares, without a body, to answer
`impl Future<Output = T>`, whose impls write an `async fn`. One of an `impl` or with a default body that is written so is a gap.

`tokio` is a mapped crate. `#[tokio::main]` makes no runtime: the block it would run runs in `main`, and `tools/crate-tests` runs a
`#[tokio::test]` as the `tokio::main` that makes the same runtime. `tokio::spawn` of an async block
written there, or of a call of an `async fn` with what the task may own, starts a thread (below), `.await` on its handle joins it, and `tokio::time::sleep` sleeps the thread, `yield_now` yields it. `tokio::sync`'s
A `Semaphore` is the runtime's own, serving its waiters in the order they came, and a permit is
given back where Rust drops it; `interval` ticks as `tokio`'s default does, missed ticks at once.
A signal is counted by a handler and a wait for one looks again every 20 ms.
What `borrow` of a `watch` channel answers is a clone of the value, not a guard of it.
A `broadcast` channel gives each receiver a queue of its own: a message is cloned for it as it is
sent, not as it is received, and the oldest is dropped from a queue over the capacity.
`mpsc`, `oneshot`, `Mutex` and `RwLock` are `std`'s channels and locks, whose calls wait by blocking the thread (a `RwLock` that need not prefer a waiting writer, as `tokio`'s does). Known differences:
a panic in a task ends the program, so the only `JoinError` is that of an aborted task; a program's threads are limited by Blood's pool, where `tokio` holds any
number of tasks; what still runs when `main` returns is ended with the process, not dropped; a `thread_local` is one for each task.

A `task_local!` is a slot per thread holding an `Option`, empty outside a scope (`emit/task_local.blood`): `LOCAL.scope(value, future).await` puts the
value there, runs the future and puts back what was there. `with`, `try_with` and `get` read it. An `async fn` of the program that only hands its two
parameters to a `scope` is read as that `scope` at every call (`World.scope_forward`), as no other function may take a future. A spawned task starts
without a value, and each future of a `join!` gets a copy of the task's. Reported: `sync_scope` and `take_value`, a scope that a `timeout`, a `select!`
or an `abort` can end, a future given what has to be worked out first, a `join!` beside a value with drop work.

A function of the program that only hands its one parameter to the runtime, as a program with one runtime writes its own `spawn`,
`spawn_blocking` and `await_sync` (`Handle::current().spawn(f)`, `block_in_place(|| runtime().block_on(f))`), is read as what it
forwards to at every call and is not written (`World.runtime_forward`). Which runtime it asks for does not matter. What is given to a
spawning one moves into a thread of its own, which ends it; what is given to a blocking one runs where it is written. An async block
run where it is written that took values with drop work is a function of its own, which ends them as it ends its parameters.

`tokio::select!` of receives (`mpsc`, `oneshot`), `JoinHandle`s and `sleep`s stays in its task: nothing is polled on the side and no future is made. The
runtime looks at each source without waiting and sleeps until a send, a channel's end or a deadline wakes it (`emit/tasks.blood`,
`rt.select_ready`), so only the arm that wins takes a message. Guards are read once, a pattern such as `Some(v)` that the channel's end
does not match disables its arm, a task's end wakes whoever waits on its handle, and the arms are asked in source order under `biased`, else from one that changes. Any other future in an
arm, and a pattern that asks more of the message than to be one, is reported.

One arm may wait itself, a call of an `async fn` or an async block, with a pattern that takes every value. It runs where it
stands with the other arms as its watch (below): one that is ready first ends it, and wins; when it is done first it wins. Arms
that are ready before it starts are looked at first, under `biased` those written before it. A second such arm, a future held
across rounds (`&mut fut`) and a pattern on such an arm that can fail are reported.

`tokio::time::timeout` round one such wait (a receive, `sleep`, `notified`, `changed`, a tick, an `acquire`, a task's handle) is
that `select!` of the wait and the time, the wait asked first as `tokio` polls it first. Round a call of an `async fn` or an async
block that waits, it is a **composite**: the time is a watch while the call runs, and `.Err` is what the call was ended by.

The runtime has what lets a wait inside a composite give up for the composite's other arms: the **watch**, a task's stack of those
arms (`rt.watch_begin`, `rt.watch_end`). A wait asks them as well as its own source (`rt.watched`) and fails `rt.Cancelled` when
one of them is ready first; its own comes first, so a result that is there is not lost. A mapped crate's op waits through
`rt.socket_wait`: where the arms are only times, the nearest is the `poll`'s own limit; where there is another arm, whoever ends it
writes to a pipe of the waiting task, polled beside the socket. Nothing looks in turns but for a signal, which nothing wakes.

`emit/cancel.blood` walks from what each composite runs over what it awaits. A function or async block found to wait has
`fails { rt.Cancelled }`, each of its waits asks the watch, and each wait and call that can fail is an exit, which drops what `?`
would and fails again (a guard or permit is given back on the way). The failure ends at the composite that set the watch, or goes
on to the one around it; no code of the program sees it. Such a function called outside every composite cannot fail, which the
caller says with a `panic` that would be a fault of the translator. Nothing is read, and nothing of a program changes, where no
`timeout` is round such code. A lock of a `tokio` `Mutex` or `RwLock` asks the watch between its turns, and a bounded `send` under it looks for room in
turns (`rt.channel_send_watched`) and, given up, takes its message back and drops it. A `timeout` straight round one of these
sets the same watch. `reqwest`'s `send` under it runs its transfer in steps of libcurl's multi interface and
drops the handle if given up (`rt.httprequest_send_watched`); `send` reads the whole answer, so `text`, `bytes`, `chunk` and
`json` wait for nothing. Reported: a trait's method under a composite, and a `timeout` of a future made earlier.

`join!` and `try_join!` are one task in `tokio`, so here each future is a thread of a scope and they share a lock: one runs at a
time, they begin in the order written, and a wait gives the lock up only when it sleeps. The first error of a `try_join!` aborts the
others, which end where they wait. A local a future is given is moved to it through a cell. Reported: a `join!` in code that
another `join!`, a `timeout`, a `select!` or an `abort` can end, a future that is no `async fn` or block, one given a `&mut` or
changing what it borrows. The futures run on Blood's pool, so with a single thread one that waits for a later one never ends.

`JoinHandle::abort` is the same watch with one arm, that the task was aborted: where a program calls it, each spawned future that
waits runs under one, leaves no value when it is ended, and its handle answers `.Err`. Differences from `tokio`: a task aborted before
it starts runs to its first wait, the `JoinError` says nothing and prints as `()`, and `AbortHandle` is reported.

## Channels

An end of an `mpsc` channel is a number, counted and ended where Rust clones and drops it (`runtime/channel.blood`). A message waits in a
slot of the slab of its type, and a Blood `Channel` carries the slot's number, so it wakes whoever waits. The channel closes when one side
has no end left, which gives Rust's errors; a dropped receiver ends the messages still queued. A rendezvous (`sync_channel(0)`) holds one
message and its sender waits for it to be taken. `recv_timeout` is woken by its source: it leaves a flag on the
channel before it looks, and a send, or the last sender's end, sets it. A receiver iterates
by receiving until that answers nothing; leaving early a loop that took one by value is a gap. `try_send` answers Rust's `TrySendError`;
on a channel of no capacity it succeeds only while a receiver is blocked waiting.

`crossbeam_channel` is a mapped crate over the same channels, with error types of its own since its errors say other things than
`std`'s. Its `select!`, `after`, `tick`, `never` and timed sends are gaps.

`flume` is one more, but for its errors, which stay the crate's own types. A task is a thread here, so `recv_async` and `send_async` are the
calls without `_async`. Each message goes to one of the receivers, and what is left ends with the last end of all, not with the last
receiver. Gaps: its streams and sinks, `drain`, timed sends, `WeakSender`, `Selector`, an `_async` future that is kept and polled by hand,
and one that a `timeout`, a `select!` or an `abort` can end.

## Processes

`std::process::Command` is a runtime struct that `posix_spawn` starts (`runtime/system.c`), looking a bare name up on the `PATH` the
child gets and ignoring `SIGPIPE` here as a Rust program does, so a child that stops reading is an error and not the end of this one.
`output` reads both pipes as either has something. `Child` and its pipes close their descriptors where Rust drops them. `envs`,
`arg0`, `pre_exec`, `uid`, `Stdio::from` and reading a `Command` back are gaps.

Standard output holds what follows the last line end, 1,024 bytes at most, as Rust's `Stdout` does (`runtime/streams.c`): `print!`, the
stream and a `BufWriter` over it share it. It leaves with the next line end, a flush, and where the program ends, exits or panics, but not
at an `abort`. `streams.c` has an `_exit` of its own for that, since Blood ends there on an exit or a panic: a program that calls
`libc::_exit` itself writes what is held, which Rust would lose.

`BufReader` and `BufWriter` are runtime structs over a descriptor (`runtime/io.blood`), made from a `File`, a standard stream
or a child's pipe, with Rust's buffer size, or the one `with_capacity` asks for, and its flush points; over anything else (a slice, a `Cursor`, `&File`, the program's own
reader) they are a gap. A `for` over `lines()` closes the descriptor at the end of the enclosing scope, not of the loop. `bytes`,
`split`, `fill_buf`, `consume`, `get_ref` and `into_inner` are gaps.

A `Read::take(n)` read at once (`r.take(n).read_to_end(..)`), of a reader given by value, is one bounded read that owns the
reader and ends it: of a `File` (`read`, `read_to_end`, `read_to_string`), a `TcpStream` or `UnixStream` (`read_to_end`) and a
`BufReader` (`read_to_end`, `read_to_string`). One kept, over a borrow, or over the program's own reader is a gap, but for
`let mut rest = (&mut *r).take(n); io::copy(&mut rest, w); rest.limit()`, where nothing else reads `rest`: the local is
the count that is left, and the copy reads `r` up to it.

`write_all` on a type of the program that leaves it to the trait is written out where it is called (`lower_write_all`): the loop
over the type's own `write`, with std's answers for a `write` that takes nothing (`WriteZero`) or was interrupted (asked again).
`io::copy` into such a type is the same loop. On a value made for the call it is a gap.

`Cursor` is a runtime struct over bytes (`runtime/io.blood`): over a `Vec<u8>` it is given, or over a copy of a slice it only
reads. A `Cursor` that writes through a borrow (`&mut` of an array, a slice or a `Vec`), and one over anything but bytes, is a gap.

`UnixStream`, `UnixListener`, `TcpStream` and `TcpListener` are runtime structs over a descriptor (`runtime/net.blood`,
`streams.c`), closed where Rust drops them, with the addresses of their ends as they were when they were made. A `SocketAddr` is
its text and port. `SocketAddrV4` and `SocketAddrV6` are structs of their parts, which become a `SocketAddr` by `from`. Gaps:
`incoming`, the variants `SocketAddr::V4` and `V6` in a pattern or built, a `SocketAddrV4` or `V6` given to `connect` or `bind`; a
`SocketAddrV6` with a flow stops the program as it becomes a `SocketAddr`.

`Ipv4Addr` is its 32 bits, `Ipv6Addr` its 128 as two halves and `IpAddr` an enum of the two (`runtime/ip.blood`), plain values that
print and parse as Rust's do. `SocketAddr::new` writes the text of an address, and `ip()` reads it back, without a zone.

## Threads

The translator works in stages, and each hands the next something that no longer changes:

1. Read every crate's JSON in parallel into a `krate.Part`, join their names in dependency order, and follow the types in parallel.
2. Take the dumps in batches of bounded size. Read a batch in parallel, then `Program.open` its crates in dependency order.
3. Translate in parallel. A `World` is a read-only view of the `Program` and one crate's dump, and a `Job` is a few items of one module.
4. Join each job's `Output` in the order of the jobs, then close the effects and write the files.

What an item's translation finds out goes into its own `Output` or `Cx`, never into something another item reads. So the output is the same
for any number of threads, which `tests/run` checks. `BLOOD_THREADS=1` also names each crate as it is reached, to find a crash.

A finder, which reads bodies to note something in the `Program`, keeps that too in two steps: it looks at them on all threads changing
nothing, then notes what it found on one thread, in the order of the bodies. What a later step of the same finder reads of the
`Program` must not be something noting changes, or the bodies looked at side by side would have missed it.

## Blood versions

Blood is pre-alpha and each release may break the one before. One constant, `BLOOD_VERSION` in
`migrate/migrate.blood`, names the release Bloodclaat is written for; `package.blood`, the flake, CI
and the README repeat it (`tests/versions`), and every translated package is pinned to it.

`bloodclaat.json` in a translated package holds the translator's version and commit, the Blood and
Rust versions, and for each crate its name, version and the hash of its dump and JSON, then the hash of
each generated file. Nothing in it depends on the machine or the time, so the same input gives the
same file. `place` (in `migrate/source.blood`) uses the hashes to write over an earlier translation:
equal files are not touched, files no longer made are removed, and if a person changed or deleted one,
nothing is written without `--force`. Files nobody listed are never touched.

`bloodclaat migrate` applies the steps of `migrate/migrate.blood` in order. A step is a table: full
paths that moved (renamed wherever written, since Blood has no imports), paths whose meaning changed
(reported), and what only `blood check` can find (printed). It reads tokens, so comments and strings
stay, and code in `${..}` is code. It never guesses: a package that declares the namespace of a moved
name itself is told, not rewritten. A change that a table cannot say gets a function over the tokens
of `migrate/migrate.blood` beside `apply`.

A new Blood version, in one commit: run `tools/next-blood X.Y.Z`, add the step from the release's
`UPGRADE.md`, `api-diff.txt` and what breaks, with a case in `tests/migrations`, move `BLOOD_VERSION`
and the places that repeat it, and change the runtime and the emitter to what the new version wants.
## Handles to structs

Which of the two a struct whose pointer the program makes with `Box::into_raw` gets depends on its layout alone:
**`repr(C)` or `repr(transparent)`, or no `repr` and a first field that is a reference or pointer to a table of functions: kept at its C address (below). Any other: a handle.** C cannot depend on the
layout of the latter, so its value stays a Blood value in the slab of its type (the locked one `Arc` uses, so other
threads reach it), and its pointer is the address of a cell of C memory that holds the type's tag and the slot.
`&T`, `*const T` and `*mut T` are that address (`rt.Ptr`), so comparing, null, `*mut c_void` to C and back, `as usize`
and atomics of it work as for any pointer. `Box::into_raw(Box::new(T { .. }))` puts the value in a slot, `(*p).field`
reads a copy of it, `drop(Box::from_raw(p))` takes it out, clearing the cell. `(*p).field = v` and `+=`, through the
pointer or a `&mut` to the struct, work `v` out, take the value out of its slot, change the field and put it back:
other writes and reads wait that long, so two threads writing different fields lose neither. Cells are never freed, so a pointer
never comes to name another value: a use after `from_raw`, a second `from_raw` and an address that is no such cell
of this type stop the program.

It is chosen once per struct for the whole program (see below), where every use in reached code fits, and then: the struct is not an enum, has no
parameters; it has no derives and no trait impls but `Send` and `Sync`; each field is an atomic (a
cell of its own) or a value that nothing changes in place and that has no drop work; it is made only by the literal
in `into_raw(Box::new(..))` and appears by value nowhere else; no field has its address taken,
and a field or the struct is written only as above or under a `&mut` (below), an atomic one not as a whole. Anything else keeps the gap at `into_raw`, which names it. Not yet: `Drop`, `from_raw` whose box
is kept.

A field that is an `Option` of a reference holds the value and only `None` is ever put there: a slot keeps no view.
Putting `Some` there, or a `&mut` of the field anywhere but to `as_mut` or a pattern, is a gap, so what reads it
finds nothing.

### A `&mut` of a handle struct

Where reached code writes a handle struct through its pointer by borrowing it (`&mut *p`, `(*p).a.bump()`), the
struct is **loaned**: `&T` and `&mut T` parameters and locals are the value itself (`mut T`), and only `*const T`,
`*mut T` and references that are stored are the address. Where the address is reached to be written, the value is
taken out of its slot (`handle::lease`, a guard like `RefCell::borrow_mut`'s) and put back by the guard's drop, on
every way out. A `&*p` that writes nothing is a copy of the value. A borrow within one statement is leased around that statement, once per pointer however often it
names it; one a `let` holds is leased to the last use of the local. While it is out the slot is empty and a second
reach, `(*p).field` included, panics with "already mutably borrowed". `p.as_mut()` that is opened where it stands (`let else`, `if let`, `match`,
alone or as part of a tuple) is the null test it is, and what the name reaches is reached through `p`
(`World.open_tested_pointers`). A `&T` that `Some(x)` takes out of an `Option` is the address stored there.
Gaps: a reference to a loaned struct answered, stored, cast to a pointer or bound by another pattern; a borrow through a pointer that is not a local or a field
of one; one answered out of the statement that leased it; one a `let` keeps of an element.

### A handle in given memory

A struct that C layout cannot hold (see "Structs at their C address" for what it can), written with `ptr.write` into
memory the program allocated, is a loaned handle too: the value goes into a slot and the memory's first 16 bytes name
it. It is chosen only where no reached code reads or copies its bytes: no `read`, `write_unaligned`, `replace`,
`copy`, `copy_nonoverlapping` or `write_bytes` through its pointer, no cast but to itself, `u8`, `c_void` or an empty
struct, and C is not given its address.

The runtime keeps these cells by address. Every free asks for the cells inside the block, releases their slots and
only then frees it, so no other thread can have the address first: Rust's `dealloc` with the layout's size, C's
`free` with `malloc_usable_size`. `realloc` moves the cells with the bytes and releases those past the new end. A
second `write` at an address releases the old value, and `drop_in_place` releases it. Rust drops nothing when bytes
are freed, and the struct has no drop work. Nothing of this is written for a program without such a struct. **Not
seen**: `munmap`, a free made inside a C library, `free` called through a function pointer of C's (taking `free` as a
value is a gap) and a list made from raw parts that frees the block. The slot then stays until something is written
there again.

## Structs at their C address

A struct that is boxed and made raw, and then read and written through pointers (a COM object, a
block C is handed), is one place in memory that every pointer and reference to it names. Such a
struct has its C layout and its address as its only representation: `&T`, `&mut T`, `*const T`
and `*mut T` are `rt.Ptr`. The choice is made once per struct, over the typed bodies of every crate, before
anything is written, and counts only items the program reaches. It is made in the first pass over the dumps,
dependencies first: a struct is taken up where the crate that declares it makes its box raw, and every body from
there on either fits or takes it back, so `pub` is no reason against it; one made raw only outside its crate is
rejected, since earlier crates were not looked at with it in mind. Where a use does not
fit, nothing changes, and the gap at `into_raw` names the first such use.

A struct without `repr(C)` is a handle where it fits one (see the row of `Box::into_raw`). Where it does not, as one with
a lock, a list or a `Drop` in it, or as one whose field's address is taken or which is read where it is owned, it lies at an address all the same (`why_unfit`, and `scan_resident` where a body shows it), in the layout `repr(C)` would give its
fields: C has none to go by and only hands the pointer back, and every read is of a field by name. A cast of the pointer
that counts on offsets of its own is not seen.

Uses that fit now:

- the struct is `repr(C)`, without parameters, derives or trait impls (`Send`, `Sync` and
  `Drop` aside), with fields that are numbers, thin pointers, atomics, and arrays of these;
- it is made only as `Box::into_raw(Box::new(T { .. }))`, each atomic field by its `new`, and ended
  only as `drop(Box::from_raw(p))`, which runs `Drop::drop` on the memory and then frees it;
- its fields are read, written and borrowed through a reference or pointer; a pointer to it is
  stored, passed, returned, cast and asked whether it is null;
- it appears nowhere by value, but as a `static` that is not `mut`, which is C data at its address: not as a local, parameter, pattern, field, constant or generic
  argument.

An array lies in line, element after element: one element is read and written at its place, the index checked
against the length, the whole is a copy, `&mut` of it handed to a function is what a raw slice is, and `as_ptr`
of it is its address in the struct.

What each field becomes: a number or pointer is that at its `repr(C)` offset; an atomic is the
number at its offset, read and changed atomically by `rt.Mem` on the address, so threads and C see
the same memory.

Not yet, and how each is to be done. The struct keeps its C layout as a whole, because C and title
code read more than the first word of some objects; nothing moves out of it but what C cannot hold.

- **By value.** A value of such a struct is the address of memory it owns, the same as a `Box` of it.
  Making one allocates and writes the fields; a move hands the address on; `Box::new`, `into_raw`
  and `from_raw` change nothing; a value that ends runs its drop work and is freed; a `Copy` or
  `clone` is new memory. So `Box<T>` need not be told apart from `T`, and a local, parameter, answer
  or field of a type stops being a reason against it.
  An `Option`, a `Result` or both may hold one: `?`, `ok_or`, `unwrap` and the like hand the address on (`hands_whole`), and
  one that is not taken out ends there. `as_ref`, `map` and other calls on such an `Option`, and a list or tuple of them, are gaps.
- **A `Box` of a `repr(C)` struct in a field.** In a struct with a layout of ours the value lies in line, as one without the
  box: its address stays as long as its owner does, and `&*s.status` is it. Taking the box out of its owner copies the value,
  which then has another address. In a `repr(C)` struct C finds a pointer there, which is not made yet: a gap that names the field.
- **Nested by value.** The inner struct lies at its offset. A move into the field copies the bytes
  there and frees the memory they came from; a move out does the reverse. `&outer.inner` is the
  outer address and the offset. An inner struct that is plain data elsewhere stays plain data: it is
  read and written whole at the offset, and its address is given only where a raw pointer is made.
- **Arrays of them in a struct** (`devices: [Device; 3]`), done: the items lie in line. Wherever the array is reached,
  `&[Device; 3]` or `&mut [Device]` is the list of the items' addresses (`lower_rows`, `row_address`), which is only
  read: what is written is what an address leads to. `a.items[i]` is worked out without the list. The array is made of
  its items or by `array::from_fn`, in the literal of what holds it; each item is ended, in order, with it. Not yet: a
  list of them (`Vec<Device>`), one assigned over, moved, taken apart by a pattern or cut into ranges, and the list
  of more than 64 items.
- **A plain struct with derives but no `Copy`** (`Default`), in such a struct, is written field by field.
- **A box leaked into a `NonNull`** (`NonNull::from(Box::leak(b))`) is one made raw, and `p.as_ref()` is `&*p.as_ptr()`
  (`lower_non_null`): a counted object held by a guard is an object like any other.
- **With type parameters**, done for types: the struct has a layout for each type it is given (`field_in_place`), and
  every function that names it with a parameter of its own is copied for that type (`lent_from_pointer`), so a table
  holds `release::<File>` and `release::<Queue>`. A field of type `T` that C cannot hold lies in a slot like any
  other. Not yet: a `Drop` of the struct itself, and const parameters.
- **Fields C cannot hold** (`Vec`, `String`, `Arc`, locks, closures, a `T` that is one of these). A
  number in the field's place names the value in a slab of the field's type; the field keeps its Rust
  size, so what follows it stays where C looks. `World.rust_room` works that size out. Where it
  cannot (an enum with data, a `OnceLock`, an `Option` of a struct, a size under eight bytes) the field takes
  the eight bytes of its number, and the address of a field after it is a gap that names it
  (`World.after_unmeasured`). The report names each such field on a line of its own, `size not known: Entry.state, before told`, and
  counts them: a note, no gap. `size_of` of such a struct has no answer. A read by C, or through a pointer
  cast and counted on from the start of the struct, cannot be seen here. The value leaves the slab once: when the field is
  moved out or written over, or when the struct ends, after `Drop::drop` and in the order of the
  fields.
- **Trait impls**, done for a trait without parameters that is reached through a bound or called on the
  type itself: every method with a receiver leaves its trait, for all types that have it
  (`World.receivers_apart`), as one with effects does, and takes the address; a default is copied for
  the struct (`body_at_address`). One that answers a `&AtomicX` answers the atomic's address, where
  every struct that has the trait lies at a C address (`lend_owned_atoms`); else it is a gap. Behind
  `dyn` such a struct stays a gap.
- **Without a `repr`, a table first** (`emit/c_objects.blood`), as a COM object whose first field is a
  `&'static Vtbl<5>`: C reads the first word and finds the table, so a handle cannot stand for it. The table
  lies at the start; the fields after it have offsets of ours, which differ from those of `rustc`. Rust leaves that
  layout unspecified, so no right program can tell. One that counts on it all the same, by a cast to another type
  or through a `void *`, reads our offsets, which nothing here sees. With a field aligned to more than eight
  bytes, which would come before the table, the struct is a gap. Its atomics lie in place.
- **Generic functions** that box, borrow or end a `T` behind a `*mut T`, or read or write one through it, (`new<T>`, `this<T>`, `hand_out<T>`) have a
  copy for each such struct.
- **`pub`.** The choice is made over every crate of the program, so a use in another crate counts
  like one at home.

## Dumps held packed

Each dump is read once (`main.blood`, `open`). `thir.Raw` is its text, taken apart; `thir.Dump.pack`
parses every body and keeps it as bytes (`thir/pack.blood`), with every name and type once in the
crate's tables, and drops the text. A body is decoded at each ask (`World.thir`).

- A new variant or field of a body's types is added in `thir/pack.blood`, where it is written and where
  it is read back. A variant left out does not compile. A field does not either, as long as it has no
  default, so give the types of `thir/body.blood` none. `Ty` is kept whole.
- What is asked of a body without reading it is a method of `Dump`, answered when the body was packed
  (`thir/dump.blood`), from the text (`thir/raw.blood`). Nothing else sees the text.
- With `BLOODCLAAT_CHECK_PACK` set, a run traps on a body that does not come back from its bytes as it
  was parsed. `tests/run` sets it.

## Incremental runs

A run keeps `OUT_DIR.bloodclaat-run` beside the output folder, never inside the package: a key, the
exit code, the report, and each Rust source it read with its hash.

- The key is the translator binary, `--all`, the toolchain names it was told, the runtime files, and
  for each crate its line of the list and the bytes of its dump and JSON.
- A run with the same key, the same sources and an untouched package says the stored report again
  and stops. Anything else translates all of it: too much work is allowed, an old answer never is.
  `--fresh` translates whatever is stored.
- The file is locked while a run works, so a second run into the same folder waits.
- It carries a hash of itself. A cut,
  foreign or older one counts as none.
- Files with the same text are not touched and files no longer made are removed, with the folders
  that leaves empty (`migrate.place`).
- With `--cache DIR` (off without it) each crate's dump is kept there packed (`runs.blood`,
  `thir/dump.blood`), and a later run over the same dump neither parses it nor looks at its text;
  only its bytes are hashed, for the key of the run. An entry's name is the hash of what goes into it:
  the translator binary, the renames, the names of the crate's types and the dump. No option and
  nothing else of the program goes into a packed dump: what is reached and what is chosen are worked
  out from it in each run. An entry carries its length and hash, and one that is cut or changed is
  made again. It takes its name only once written, so runs may share a folder. The folder is kept
  under `--cache-mb` (4096), entries the last run did not use going first. `--fresh` reads none.
- Nothing else is kept per crate. Names, reach and specialisation go across crates, so reusing one
  crate's output needs every fact it took from the others, and none of that is written down yet.

Keeping a crate's output while still making those facts anew would not pay. Of 220 s over 242
crates (12 threads), reading, reach, the effects estimate and opening the crates take about 145 s,
and all of them go before the first body can be translated. A run that redoes only what a change
touches, in seconds, has to read back what each crate gave: `Program.open`, `claims` and `edges`
would each answer with one value per crate that can be merged, written and read again, and every
read a crate makes of another's value would be noted. Nothing may then write to `Program` past
those values, or a kept crate goes stale without anyone seeing it.

## The span pool (`sharded_slab`)

`sharded_slab` is **mapped, not translated**, as `arc_swap` is: it is a lock-free allocator on raw pointers, and
`tracing_subscriber`'s `Registry` keeps its spans in one.

- `Pool<T>` is a slot of its own, as a `Mutex` is, holding a pool of the runtime (`runtime/thread.blood`): the
  entries, a generation for each, how many guards each has, which are waiting to be cleared, and the free ones.
  Every holder of the handle sees one pool.
- Translated: `new`, `default`, `create_with` (`T::default()`, or a freed value as `Clear` left it, then the
  closure, outside the lock), `get`, `clear`, and the guard's `key` and deref. The type parameter for the
  configuration is dropped. The program's `impl Clear` is written as a plain function.
- A key holds the index and its generation, so a key used again does not answer for the old value.
- A guard (`Ref`) has drop work. `clear` with guards held only marks the entry: `get` then answers `None`, and the
  last guard to end runs `Clear::clear`, outside the lock, since clearing a span closes its parent in the same pool.
- A guard reads a copy of the value. That is only right where all that changes through a shared reference is shared
  by copies: an atomic field of a struct that a pool holds is made such a cell, and `get` of a value that holds a
  `Cell` or an atomic otherwise is a gap.

Not translated, so each is a gap: `Slab`, the other methods of `Pool`, a pool of values with drop work, and a pool
of a type that is not a struct or an enum without type parameters.

## A value per thread (`thread_local::ThreadLocal`)

The `thread_local` crate is mapped too: `Registry` keeps its span stack in a `ThreadLocal<RefCell<SpanStack>>`.

- `ThreadLocal<RefCell<T>>` is a slot of its own, as a `Mutex` is, holding the handle of each thread's value. A
  value is a cell of `T`'s slab, made of `T::default()` by the first `get_or_default` of its thread.
- What a thread is given of its value must be the value, not a copy, so a `RefCell<T>` of such a `T` is a handle
  wherever the program names it. A `clone` of one is a gap.
- Threads are told apart by an index that the next thread takes over, value and all, once one has ended, as the
  crate does: only as many values are made as threads ran at once.

Not translated, so each is a gap: `get_or`, `get_or_try`, iterating, `clear`, a `ThreadLocal` of anything but a
`RefCell`, and one of values with drop work.

## Places in macro code

Many rules ask whether something stands within or after something else in the source. A derive gives all it writes one place, a
repetition gives each turn the same ones, and a `macro_rules!` leaves what it wrote at its definition and what it was given at the
call. `thir/reading.blood` gives such a body places that nest as its tree does, before anything reads them: lines stay where hand code
stands and columns only count up. What reads the source (snippets, `Location`) goes by `src_line` and `src_col`, which stay. A new
rule may go by places. One that compares places of two different bodies may not.

## A list without a written type

A list filled after it is made is written with its element type. Where that cannot be written (it is a parameter of the callee),
it is `Vec.new()` and never `[]`: with Blood 0.0.23 a `loop` with a `break` whose last expression pushes to a `[]` without a type
ends after one turn, and neither the check nor the run says so. `begun` (`emit/iter.blood`) writes the line.

A parameter that a copied one takes its items to be (`I` of `impl<I> Set<I>` for `new<T: IntoIterator<Item = I>>`, where `T`
is given an iterator) is copied with it: the copy reads the items as what that iterator yields (`copy_items`).

## One value as a list

A function that answers a slice with `slice::from_ref` in one arm (regex's `HirKind::subs`)
answers every arm with a list of its own: Blood lends neither one value as a list nor an empty
one. The caller reads it like the slice. The other arms copy what they would have lent, so a call
costs as much as the list is large.

The same holds where one answer is `&[]` and the elements are plain values (regex's
`SimpleCaseFolder::mapping`): Blood returns no empty list, not even a constant's.

## A chain with closures passed on as a list

A function that takes any iterator is given a list, made before the call. Where the chain has
closures, that runs them early, which nothing tells only if they change nothing, cannot panic and
run none of the program's code (regex's `Hir::alternation`, which maps characters to ranges);
any other chain is reported.

## Walks written by hand

`regex-syntax` walks its `Ast` and `Hir` with a stack of references on the heap, so that a deep
tree does not end the call stack. Blood ties such a reference to the stack, and a stack of copies
costs a sub-tree a level, so `HeapVisitor::visit` of both is written by hand (`walked_by_hand`) as
recursion over views: the visitor gets the same calls in the same order, and an error ends the
walk. This is done for the sources of 0.8.12 alone; another version has its own body translated,
with the gaps that has. The methods of the two walks are counted as ones the runtime stands in for.

Known differences: the walk takes a frame of the call stack for each level, where Rust's takes
none. With the usual 8 MB of stack a walk of a `Hir` gets through about 130,000 levels and ends the
program with a segmentation fault beyond that. `Parser`'s `nest_limit` (250) stops a pattern long
before, as in Rust, so this takes a caller that raises the limit or builds such a tree by hand.

## A list indexed by a type of the program

Blood gives a list no `impl`, so where a `Vec` or a slice is indexed by a type the program has an
`Index` impl for, as regex-automata's `StateID`, the index is rewritten to the list at the number
that impl asks the value for: the first call of one argument in its `index` that answers a number.
`nodes[id]` becomes `nodes[id.as_usize()]`. An impl that does more than pick that element loses it.

## An adapter that numbers its items

An adapter of the program that holds an iterator beside `make(it.len())` and steps the two together,
as regex-automata's `with_state_ids`, is generic over iterators and is not written. A `for` over
`list.iter()` or `iter_mut()` through one, also under a `zip`, makes the numbers before the loop, where
Rust asserts how many there may be, and steps them first in each turn (`lower_id_loops`). The adapter is
known by the shape of its `new` and `next`. Any other use of it is a gap.

## The cache pool (`regex_automata::util::pool`)

That module alone is mapped, not translated (`emit/system.blood`): it is a lock free stack on raw pointers that hands
out the caches of a search.

- A `Pool<T, F>` is a slot of its own, as a `Mutex` is, holding the caches nobody uses, beside its `F`.
- `get` takes one, or calls `F` outside the lock when there is none, so a search inside another has a cache of its own.
- A guard holds the cache itself and has drop work: at its end, or with `put`, the cache goes back.

Known difference: the crate keeps the first cache for the thread that first asked, and may drop one that it cannot
give back at once. Here the last one given back is the next one taken, and none is dropped.
