# Shared by the tools here: the units of a dump directory and what each needs.
# A unit is one NAME-HASH there, one build of one crate. Source this with DUMPS, TARGET, OUT
# and RT exported and $OUT/bloodclaat built.

# translator FILE [FLAGS]: the translator of this checkout, built as FILE, or a copy of $BLOODCLAAT if
# that is set: two builds of one checkout at a time stop each other.
translator() {
  if [ -n "${BLOODCLAAT:-}" ]; then cp "$BLOODCLAAT" "$1"; return; fi
  local log; log=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && blood build ${2:-} -o "$1" 2>&1) || { echo "$log" >&2; exit 1; }
}

# externs UNIT: "name=unit" for every dependency that was dumped. Procedural macros run at
# compile time and std is mapped by table, so neither has a dump.
externs() {
  awk 'p == "--extern" && /=/ { print } { p = $0 }' "$DUMPS/$1.args" | while IFS== read -r name path; do
    u=${path##*/}; u=${u#lib}; u=${u%.*}
    [ ! -f "$DUMPS/$u.thir.zst" ] || echo "${name##*:}=$u"
  done
}

# closure UNIT...: those units, then everything they depend on, each once.
closure() {
  local -A seen=(); local queue=("$@") i d
  for d in "$@"; do seen[$d]=1; done
  for ((i = 0; i < ${#queue[@]}; i++)); do
    echo "${queue[i]}"
    for d in $(externs "${queue[i]}"); do
      d=${d#*=}; [ -n "${seen[$d]:-}" ] || { seen[$d]=1; queue+=("$d"); }
    done
  done
}

# document UNIT: its rustdoc JSON in $OUT/json/UNIT, with `unit` there holding "name<tab>root".
document() (
  d=$OUT/json/$1; [ ! -f "$d/unit" ] || return 0
  mkdir -p "$d"; mapfile -t a < "$DUMPS/$1.args"; cd "${a[0]}" || return 1
  name=; hash=; args=()
  for ((i = 1; i < ${#a[@]}; i++)); do
    case "${a[i]}" in
      --crate-name) name=${a[i+1]};;
      --force-warn=*) continue;;
      -l) i=$((i + 1)); continue;;
      -C)
        case "${a[i+1]}" in extra-filename=*) hash=${a[i+1]#*=-};; esac
        case "${a[i+1]}" in link-arg*|extra-filename*|metadata*|debuginfo*|embed*|opt-level*|incremental*|linker*|split*|strip*|lto*) i=$((i + 1)); continue;; esac;;
    esac
    args+=("${a[i]}")
  done
  # The compile-time environment (OUT_DIR, a build script's variables) is in the
  # unit's dep-info, in either of cargo's two layouts.
  envs=()
  dep=$(ls "$TARGET"/*/build/*/"$hash"/out/*.d "$TARGET"/*/deps/*-"$hash".d 2>/dev/null | head -1) || true
  # A program has no hash: its dep-info is under its own name, and holds OUT_DIR where it has a build script.
  [ -n "$hash" ] || dep=$(ls -t "$TARGET"/*/build/*/*/out/"$name".d "$TARGET"/*/deps/"$name".d 2>/dev/null | head -1) || true
  [ -z "$dep" ] || mapfile -t envs < <(sed -n 's/^# env-dep:\([^=]*=\)/\1/p' "$dep")
  # A member of a workspace is built from the workspace's folder, and macros such as `sqlx::migrate!`
  # read paths from the package's.
  local manifest; manifest=$(package_dir "$1" "${a[0]}")
  # Cargo sets every `CARGO_PKG_*`, empty where the manifest says nothing: `#[command(about)]` reads one.
  env CARGO_PKG_VERSION=0.0.0 CARGO_PKG_DESCRIPTION= CARGO_PKG_AUTHORS= CARGO_PKG_HOMEPAGE= CARGO_PKG_REPOSITORY= CARGO_PKG_NAME="$name" CARGO_CRATE_NAME="$name" CARGO_MANIFEST_DIR="${manifest:-${a[0]}}" "${envs[@]}" \
    rustdoc "${args[@]}" -Zunstable-options --output-format json --document-private-items --document-hidden-items \
    -o "$d" >"$d/rustdoc.log" 2>&1 || return 1
  shallow "$d/$name.json" || return 1
  printf '%s\t%s\n' "$name" "${a[0]}" > "$d/unit"
)

# The deepest JSON `shallow` leaves: `std.json`, with which the translator reads it, stops at 128 levels,
# and rustdoc writes a type such as typenum's U9223372036854775808 nearly 400 deep.
export DEEPEST=120

# shallow JSON: where JSON nests deeper than DEEPEST, cuts the type that does, no higher than it must,
# to a marker that names the item: a gap where the translator has to read it. Most files are left
# as they are, after one pass over their text.
shallow() {
  [ "$(depth "$1")" -gt $DEEPEST ] || return 0
  jq -c --argjson most $DEEPEST '
    def height: ([paths | length] | max) // 0;
    def cut($at; $item): if type == "object" then
        if $at > $most - 30 and (has("resolved_path") or has("tuple") or has("qualified_path")) and $at + height > $most
        then {"primitive": "too_deep: \($item)"} else with_entries(.value |= cut($at + 1; $item)) end
      elif type == "array" then map(cut($at + 1; $item)) else . end;
    .index |= with_entries(.value |= cut(3; .name // "an impl"))' "$1" > "$1.new" && mv "$1.new" "$1" && return 0
  echo "${1##*/} nests deeper than $DEEPEST levels: cutting it needs jq 1.8 or later, this is $(jq --version 2>&1)" >&2; return 1
}

# depth JSON: how deep its brackets outside strings go, as the rounds it takes to take away the
# innermost pairs.
depth() { perl -0777 -ne 's/"(?:[^"\\]++|\\.)*+"//g; tr/[]{}//cd; my $n = 0; $n++ while s/\[\]|\{\}//g; print $n' "$1"; }

# package_dir UNIT ROOT: the folder of the package above the unit's source, or nothing.
package_dir() {
  local src d; src=$(grep -m1 '\.rs$' "$DUMPS/$1.args") || return 0
  [[ $src == /* ]] || src=$2/$src
  d=${src%/*}
  until grep -qs '^\[package\]' "$d/Cargo.toml"; do d=${d%/*}; [ -n "$d" ] || return 0; done
  echo "$d"
}

# package_version UNIT ROOT: the version in the Cargo.toml above the unit's source, or nothing.
package_version() {
  local d v; d=$(package_dir "$1" "$2"); [ -n "$d" ] || return 0
  v=$(sed -n '/^\[package\]/,/^\[[^p]/ s/^version *= *"\([^"]*\)".*/\1/p' "$d/Cargo.toml" | head -1)
  # Else the workspace gives it.
  while [ -z "$v" ] && [ -n "$d" ]; do
    [ ! -f "$d/Cargo.toml" ] || v=$(sed -n '/^\[workspace\.package\]/,/^\[[^w]/ s/^version *= *"\([^"]*\)".*/\1/p' "$d/Cargo.toml" | head -1)
    d=${d%/*}
  done
  echo "$v"
}

# native_libs UNIT: the C libraries its build links, which build scripts name with `-l`. A static one,
# which such a script builds, is `static=NAME`.
native_libs() {
  awk 'p == "-l" { kind = /^static[:=]/ ? "static=" : ""; sub(/^[a-z]+(:[-+,a-z]*)?=/, ""); sub(/:.*/, ""); printf "%s%s ", kind, $0 } { p = $0 }' "$DUMPS/$1.args"
}

# native_file UNIT NAME: the static library of that name in the folders its build searches, or nothing.
native_file() {
  local root dir; root=$(head -1 "$DUMPS/$1.args")
  while read -r dir; do
    dir=${dir#native=}; dir=${dir#all=}; [[ $dir == /* ]] || dir=$root/$dir
    [ ! -f "$dir/lib$2.a" ] || { echo "$dir/lib$2.a"; return; }
  done < <(awk 'p == "-L" && !/^(dependency|crate|framework)=/ { print } { p = $0 }' "$DUMPS/$1.args")
}

# keep_native LIST PACKAGE: copies the static libraries that PACKAGE/package.blood names to PACKAGE/native.
# They are C and assembly of the crates' own, built by their scripts, and are linked as they are.
keep_native() {
  local unit lib file at bad=0
  grep -q 'lib_dirs: \["native"\]' "$2/package.blood" 2>/dev/null || return 0
  mkdir -p "$2/native"
  local -A from=()
  while IFS=$'\t' read -r unit lib; do
    grep -q "libs: \[.*\"$lib\"" "$2/package.blood" || continue
    file=$(native_file "$unit" "$lib"); at=$2/native/lib$lib.a
    if [ -z "$file" ]; then echo "$unit: its static library $lib is not where its build says" >&2; bad=1; continue; fi
    if [ -n "${from[$lib]:-}" ] && ! cmp -s "$file" "$at"; then echo "$unit and ${from[$lib]} each have a static library $lib: the package holds one" >&2; bad=1; continue; fi
    from[$lib]=$unit; cmp -s "$file" "$at" || cp "$file" "$at"
  done < <(awk -F'\t' '{ n = split($10, l, " "); for (i = 1; i <= n; i++) if (sub(/^static=/, "", l[i])) print $1 "\t" l[i] }' "$1")
  return $bad
}

# provenance: what the translator writes into bloodclaat.json about itself and the dumps.
provenance() {
  local here=${RT%/runtime/*}
  BLOODCLAAT_COMMIT=$(git -C "$here" rev-parse --short=12 HEAD 2>/dev/null) || BLOODCLAAT_COMMIT=unknown
  [ -z "$(git -C "$here" status --porcelain 2>/dev/null)" ] || [ "$BLOODCLAAT_COMMIT" = unknown ] || BLOODCLAAT_COMMIT+=+changes
  BLOODCLAAT_RUSTC=$(cat "$DUMPS/rustc-version" 2>/dev/null) || BLOODCLAAT_RUSTC=$(rustc -V 2>/dev/null) || BLOODCLAAT_RUSTC=unknown
  export BLOODCLAAT_COMMIT BLOODCLAAT_RUSTC
}

# translate WORK UNIT...: translate the units, the first one asked for, into WORK/out. The
# report goes to WORK/report and the translator's messages to WORK/errors. A unit that
# crashes the translator is tried again without its bodies, and named in WORK/crashed;
# what it said is in WORK/errors.1, .2 and so on.
# The libraries AS_DEPENDENCY names, with spaces between, count as dependencies, of which only what is reached is translated.
as_dependency() { if [[ " ${AS_DEPENDENCY:-} " == *" $2 "* ]] && grep -qx -- lib "$DUMPS/$1.args"; then echo dependency; fi; }

# Answers the translator's exit code. TRANSLATE_TIME bounds each try, in seconds (300).
# DUMPS/unpacked may hold the dumps as UNIT.thir, unpacked once (`tools/unpack DUMPS`), for many runs to read; it is never written to here.
translate() {
  local work=$1 u name root edition dump rc tries=0 last threads=${BLOOD_THREADS:-}; shift
  mkdir -p "$work/dumps"; : > "$work/list"; : > "$work/crashed"
  provenance
  for u in "$@"; do
    [ -f "$OUT/json/$u/unit" ] || continue
    IFS=$'\t' read -r name root < "$OUT/json/$u/unit"
    dump=$DUMPS/unpacked/$u.thir
    [ "$dump" -nt "$DUMPS/$u.thir.zst" ] || { dump=$work/dumps/$u.thir; zstd -dcqf "$DUMPS/$u.thir.zst" > "$dump"; }
    edition=$(sed -n "s/^--edition=//p" "$DUMPS/$u.args")
    printf "%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n" "$u" "$name" "$dump" "$OUT/json/$u/$name.json" "$root" "$(externs "$u" | tr "\n" " ")" "${edition:-2015}" "$(as_dependency "$u" "$name")" "$(package_version "$u" "$root")" "$(native_libs "$u")" "$(grep -qx -- panic=abort "$DUMPS/$u.args" && echo abort)" "$(sed -n 's/^feature="\(.*\)"$/\1/p' "$DUMPS/$u.args" | tr "\n" " ")" "$(grep -qx -- bin "$DUMPS/$u.args" && echo program)" "$(package_dir "$u" "$root")" >> "$work/list"
  done
  while :; do
    # What an earlier run left is written over, not remade: with nothing changed the translator does nothing.
    [ -f "$work/out/bloodclaat.json" ] || rm -rf "$work/out"; rc=0
    (ulimit -v 24000000; BLOOD_THREADS=$threads timeout "$((${TRANSLATE_TIME:-300} * (threads == 1 ? 4 : 1)))" "$OUT/bloodclaat" --force ${ALL:-} "$work/list" "$RT" "$work/out") >"$work/report" 2>"$work/errors" || rc=$?
    case $rc in 0|3) break;; esac
    # Only on one thread does it say which crate it was at.
    if [ "$threads" != 1 ]; then threads=1; continue; fi
    last=$(sed -n 's/^bloodclaat: translating //p' "$work/errors" | tail -1)
    [ -n "$last" ] && [ $((tries += 1)) -le 5 ] && ! grep -qxF "$last" "$work/crashed" || break
    cp "$work/errors" "$work/errors.$tries"; echo "$last" >> "$work/crashed"; : > "$work/dumps/$last.thir"; threads=${BLOOD_THREADS:-}
    awk -F'\t' -v OFS='\t' -v u="$last" -v empty="$work/dumps/$last.thir" '$1 == u { $3 = empty } 1' "$work/list" > "$work/list.new" && mv "$work/list.new" "$work/list"
  done
  rm -rf "$work/dumps"
  case $rc in 0|3) keep_native "$work/list" "$work/out" || rc=3;; esac
  return $rc
}
