# Write one random program whose answer depends on the order and count of side effects:
# awk -v seed=N -f effects.awk
# `t` prints each call, blocks change locals that are read beside them, and integers wrap.
function r(n) { return int(rand() * n) }
function pick(s,   a, n) { n = split(s, a, " "); return a[r(n) + 1] }
function id() { return ++ids }
function t(d) { return "t(" id() ", " num(d) ")" }
function var() { return pick("x y") }
function mutate(d,   v) { v = var(); if (still) return v; return "{ " v " = " v ".wrapping_mul(3).wrapping_add(" t(d) "); " v " }" }
function num(d,   k, v) {
  if (d <= 0 || rand() < 0.2) { k = r(4); return k == 0 ? r(50) "u64" : k == 1 ? var() : k == 2 ? "p." pick("a b") : "arr[" r(4) "]" }
  d--; k = r(34)
  if (k == 0) return "(" num(d) ")." pick("wrapping_add wrapping_sub wrapping_mul min max saturating_sub") "(" num(d) ")"
  if (k == 1) return "(" num(d) " " pick("& | ^") " " num(d) ")"
  if (k == 2) return t(d)
  if (k == 3) return mutate(d)
  if (k == 4) return "arr[(" num(d) " % 4) as usize]"
  if (k == 5) return "v[(" num(d) " as usize) % v.len()]"
  if (k == 6) return "two(" num(d) ", " num(d) ")"
  if (k == 7) return "(if " cond(d) " { " num(d) " } else { " num(d) " })"
  if (k == 8) return "(match " num(d) " % 6 { 0 => " num(d) ", 1 | 2 => " num(d) ", m if m > " pick("x y p.a") " % 6 => m, _ => " num(d) " })"
  if (k == 9) return "(match (" num(d) " % 3, " num(d) " % 3) { (0, q) => q, (q, 0) => q.wrapping_add(1), _ => " num(d) " })"
  if (k == 10) return opt(d) ".unwrap_or(" num(d) ")"
  if (k == 11) return opt(d) ".unwrap_or_else(|| " lazy(d) ")"
  if (k == 12) return opt(d) ".map_or(" num(d) ", |q| q.wrapping_add(" lazy(d) "))"
  if (k == 13) return opt(d) ".map_or_else(|| " lazy(d) ", |q| q ^ " lazy(d) ")"
  if (k == 14) return res(d) ".unwrap_or(" num(d) ")"
  if (k == 15) return res(d) ".unwrap_or_else(|u| u.wrapping_add(" lazy(d) "))"
  if (k == 16) return res(d) ".map_or(" num(d) ", |q| q.wrapping_add(" lazy(d) "))"
  if (k == 17) return res(d) ".map_or_else(|u| u ^ " lazy(d) ", |q| q ^ " lazy(d) ")"
  if (k == 18) return "(if let Some(q) = " opt(d) " { q.wrapping_add(" num(d) ") } else { " num(d) " })"
  if (k == 20) return "q_opt(" opt(d) ", " num(d) ").unwrap_or(" t(d) ")"
  if (k == 21) return "q_res(" res(d) ", " num(d) ").unwrap_or_else(|u| u)"
  if (k == 22) return "mk(" num(d) ").sum(" num(d) ")"
  if (k == 23) return "(P { b: " num(d) ", a: " num(d) " }." pick("a b") ")"
  if (k == 24) return "(P { a: " num(d) ", ..mk(" num(d) ") }." pick("a b") ")"
  if (k == 25) return "(" num(d) ", " num(d) ")." r(2)
  if (k == 26) return "[" t(d) "; 3][" r(3) "]"
  if (k == 27) return "[" num(d) ", " num(d) "][(" num(d) " % 2) as usize]"
  if (k == 28) return "(" num(d) ").checked_" pick("add sub mul") "(" num(d) ").unwrap_or(" num(d) ")"
  if (k == 30) return "(" num(d) " / (" num(d) " | 1))"
  if (k == 31) return "(" num(d) ")." pick("wrapping_shl wrapping_shr rotate_left rotate_right") "(" num(d) " as u32)"
  if (k == 32) return opt(d) ".unwrap_or_default()"
  return "(" num(d) " " pick("+ - *") " " r(2) "u64)"
}
function cond(d,   k) {
  if (d <= 0) return "(" num(0) " " pick("== != < <= > >=") " " num(0) ")"
  d--; k = r(8)
  if (k < 2) return "(" num(d) " " pick("== != < <= > >=") " " num(d) ")"
  if (k == 2) return "(" cond(d) " " pick("&& ||") " " cond(d) ")"
  if (k == 3) return "(!" cond(d) ")"
  if (k == 4) return opt(d) ".is_some_and(|q| q > " lazy(d) ")"
  if (k == 5) return opt(d) "." pick("is_some is_none") "()"
  if (k == 6) return res(d) "." pick("is_ok is_err") "()"
  return "matches!(" num(d) " % 4, 1 | 2 if x > y)"
}
# The body of a closure, which may print but not change a local another closure reads.
function lazy(d,   s) { still++; s = t(d); still--; return s }
function opt(d,   k) {
  if (d <= 0 || rand() < 0.3) return "o(" t(d) ")"
  d--; k = r(13)
  if (k == 0) return opt(d) ".map(|q| q.wrapping_add(" lazy(d) "))"
  if (k == 1) return opt(d) ".and_then(|q| o(q ^ " lazy(d) "))"
  if (k == 2) return opt(d) ".filter(|q| *q > " lazy(d) ")"
  if (k == 3) return opt(d) "." pick("or and xor") "(" opt(d) ")"
  if (k == 4) return opt(d) ".or_else(|| o(" lazy(d) "))"
  if (k == 5) return opt(d) ".zip(" opt(d) ").map(|(a, b)| a.wrapping_sub(b))"
  if (k == 6) return res(d) "." pick("ok err") "()"
  if (k == 7) return "(if " cond(d) " { Some(" num(d) ") } else { None })"
  if (k == 8) return "arr.get((" num(d) " % 6) as usize).copied()"
  if (k == 9) return "v.get((" num(d) " % 6) as usize).copied()"
  if (k == 10) return "(" num(d) ").checked_sub(" num(d) ")"
  if (k == 11) return "(" cond(d) ").then(|| " lazy(d) ")"
  return "(" cond(d) ").then_some(" num(d) ")"
}
function res(d,   k) {
  if (d <= 0 || rand() < 0.3) return "e(" t(d) ")"
  d--; k = r(6)
  if (k == 0) return res(d) ".map(|q| q.wrapping_add(" lazy(d) "))"
  if (k == 1) return res(d) ".map_err(|q| q.wrapping_add(" lazy(d) "))"
  if (k == 2) return res(d) ".and_then(|q| e(q ^ " lazy(d) "))"
  if (k == 3) return opt(d) ".ok_or(" num(d) ")"
  if (k == 4) return opt(d) ".ok_or_else(|| " lazy(d) ")"
  return res(d) "." pick("and or") "(" res(d) ")"
}
function place(d,   k) {
  k = r(7)
  if (k == 0) return var()
  if (k == 1) return "p." pick("a b")
  if (k == 2) return "arr[(" num(d) " % 4) as usize]"
  if (k == 3) return "v[(" num(0) " as usize) % 3]"
  if (k == 4) return "ps[(" num(d) " % 2) as usize]." pick("a b")
  if (k == 5) return "grid[(" num(d) " % 2) as usize][(" num(d) " % 2) as usize]"
  return var()
}
function stmt(ind, d,   k, i) {
  k = r(12)
  if (k <= 2) { print ind place(2) " = " num(3) ";"; return }
  if (k == 3) { print ind place(2) " " pick("^= &= |=") " " num(3) ";"; return }
  if (k == 4) { i = var(); { print ind i " ^= " mutate(2) ";" }; return }
  if (k == 5) { print ind "v.push(" num(3) ");"; return }
  if (k == 6 && d > 0) { print ind "if " cond(3) " {"; stmt(ind "    ", d - 1); print ind "} else {"; stmt(ind "    ", d - 1); print ind "}"; return }
  if (k == 7 && d > 0) { print ind "for i in (" num(2) " % 3)..(" num(2) " % 5) {"; print ind "    x = x.wrapping_add(i);"; stmt(ind "    ", d - 1); print ind "}"; return }
  if (k == 8 && d > 0) { i = "n" id(); print ind "let mut " i " = 0u64;"; print ind "while " i " < 3 && " cond(2) " {"; print ind "    " i " += 1;"; stmt(ind "    ", d - 1); print ind "}"; return }
  if (k == 9) { still++; print ind "println!(\"{} {} {}\", " num(3) ", " num(3) ", " var() ");"; still--; return }
  if (k == 10) { print ind "{ let by = " num(3) "; add(&mut " pick("x y p.a p.b") ", by); }"; return }
  if (k == 11) { print ind "mk(" num(2) ").sum(" num(2) ");"; return }
  if (rand() < 0.5) { i = "q" id(); print ind "let Some(" i ") = " opt(3) " else { return " t(2) "; };"; print ind "x ^= " i ";"; return }
  print ind "let _ = " num(3) ";"
}
BEGIN {
  srand(seed)
  print "//! Random program of side effects, seed " seed "."
  print "#[derive(Clone, Copy)]\nstruct P {\n    a: u64,\n    b: u64,\n}"
  print "impl P {\n    fn sum(self, by: u64) -> u64 {\n        println!(\"sum {} {}\", self.a, by);\n        self.a.wrapping_add(self.b).wrapping_mul(by | 1)\n    }\n}"
  print "fn t(id: u32, v: u64) -> u64 {\n    println!(\"t{} {}\", id, v);\n    v\n}"
  print "fn o(v: u64) -> Option<u64> {\n    if v % 3 == 0 { None } else { Some(v / 3) }\n}"
  print "fn e(v: u64) -> Result<u64, u64> {\n    if v % 4 == 1 { Err(v / 4) } else { Ok(v / 2) }\n}"
  print "fn two(a: u64, b: u64) -> u64 {\n    println!(\"two {} {}\", a, b);\n    a.wrapping_mul(7).wrapping_sub(b)\n}"
  print "fn mk(v: u64) -> P {\n    println!(\"mk {}\", v);\n    P { a: v, b: v ^ 5 }\n}"
  print "fn add(to: &mut u64, v: u64) {\n    *to = to.wrapping_add(v);\n}"
  print "fn q_opt(a: Option<u64>, b: u64) -> Option<u64> {\n    let q = a?;\n    println!(\"some {}\", q);\n    Some(q.wrapping_add(b))\n}"
  print "fn q_res(a: Result<u64, u64>, b: u64) -> Result<u64, u64> {\n    let q = a?;\n    println!(\"ok {}\", q);\n    Ok(q.wrapping_add(b))\n}"
  for (f = 0; f < 6; f++) {
    print "fn f" f "(mut x: u64, mut y: u64) -> u64 {"
    print "    let mut p = P { a: " r(90) ", b: " r(90) " };"
    print "    let mut ps = [p, P { a: " r(90) ", b: " r(90) " }];"
    print "    let mut arr = [" r(90) "u64, " r(90) ", " r(90) ", " r(90) "];"
    print "    let mut grid = [[" r(90) "u64, " r(90) "], [" r(90) ", " r(90) "]];"
    print "    let mut v: Vec<u64> = vec![" r(90) ", " r(90) ", " r(90) "];"
    n = 3 + r(5)
    for (i = 0; i < n; i++) stmt("    ", 2)
    print "    println!(\"{} {} {} {} {:?} {:?} {:?}\", x, y, p.a, p.b, arr, grid, v);"
    print "    x ^ y ^ p.a ^ p.b ^ arr[0] ^ ps[0].a ^ ps[1].b ^ grid[1][1]\n}"
  }
  print "fn main() {"
  for (f = 0; f < 6; f++) print "    println!(\"f" f " {}\", f" f "(" r(100) ", " r(100) "));"
  print "}"
}
