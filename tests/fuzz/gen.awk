# Write one random, well-defined Rust case: awk -v seed=N -f gen.awk
# Integers wrap as in an optimised build; divisors are made non-zero, shifts and
# indexes are reduced, so a difference from the Blood output is a translator bug.
function r(n) { return int(rand() * n) }
function pick(s,   a, n) { n = split(s, a, " "); return a[r(n) + 1] }
function ty() { return pick("u8 u16 u32 u64 i8 i16 i32 i64 usize") }
function lit(t,   v) {
  if (rand() < 0.3) return "(" t "::" pick("MAX MIN") ")"
  v = r(t ~ /8$/ ? 100 : 30000)
  if (t ~ /^i/ && rand() < 0.4) return "(-" v t ")"
  return v t
}
# A variable of type t in scope, or "".
function var(t,   i, n, c) {
  for (i = 1; i <= nv; i++) if (vt[i] == t) c[++n] = vn[i]
  return n ? c[r(n) + 1] : ""
}
function leaf(t,   v, o) {
  if (rand() < 0.75) {
    v = var(t); if (v != "") return v
    o = ty(); v = var(o); if (v != "") return "(" v " as " t ")"
  }
  return lit(t)
}
function expr(t, d,   k, a, b, o) {
  if (d <= 0 || rand() < 0.25) return leaf(t)
  k = r(18); d--
  if (k == 0) return "(" expr(t, d) " " pick("+ - * & | ^") " " expr(t, d) ")"
  if (k == 1) return "(" expr(t, d) " " pick("/ %") " (" expr(t, d) " | 1" t ")" ".max(1" t "))"
  if (k == 2) return "(" expr(t, d) " " pick("<< >>") " (" expr("u32", d) " % " width(t) "))"
  if (k == 3) return "(" expr(t, d) ")." pick("wrapping_add wrapping_sub wrapping_mul saturating_add saturating_sub saturating_mul min max") "(" expr(t, d) ")"
  if (k == 4) return "(" expr(t, d) ")." pick("checked_add checked_sub checked_mul checked_div checked_rem") "(" expr(t, d) ").unwrap_or(" leaf(t) ")"
  if (k == 5) return "((" expr(ty(), d) ") as " t ")"
  if (k == 6) return "(if " cond(d) " { " expr(t, d) " } else { " expr(t, d) " })"
  if (k == 7) return "(!" expr(t, d) ")"
  if (k == 8) return "(" expr(t, d) ")." pick("rotate_left rotate_right") "(" expr("u32", d) ")"
  if (k == 9) return "((" expr(t, d) ")." pick("count_ones leading_zeros trailing_zeros count_zeros") "() as " t ")"
  if (k == 10) { o = ty(); return "match " expr(o, d) " % " (o ~ /8$/ ? 10 : 20) " { " arms(o, t, d) " }" }
  if (k == 11) return "h" t "(" expr(t, d) ", " expr(t, d) ", log)"
  if (k == 12) return "{ let q" d " = " expr(t, d) "; q" d ".wrapping_mul(q" d ") }"
  if (k == 13) return "Shape::" shape(d) ".area_" t "()"
  if (k == 14) return "(items[(" expr("usize", d) ") % items.len()] as " t ")"
  if (k == 15) return "(" expr(t, d) ").wrapping_neg()"
  if (k == 16) return "(" expr(t, d) ").overflowing_" pick("add sub mul") "(" expr(t, d) ")." pick("0")
  return "(" expr(t, d) ", " expr(t, d) ")." r(2)
}
function width(t) { return t ~ /8$/ ? 8 : t ~ /16$/ ? 16 : t ~ /32$/ ? 32 : 64 }
function cond(d,   t, k) {
  k = r(7); t = ty()
  if (d <= 0 || k < 3) return "(" expr(t, d - 1) " " pick("== != < <= > >=") " " expr(t, d - 1) ")"
  if (k == 3) return "(" cond(d - 1) " " pick("&& ||") " " cond(d - 1) ")"
  if (k == 4) return "(!" cond(d - 1) ")"
  if (k == 5) return "matches!(" expr("u8", d - 1) ", " pat() " | " pat() ")"
  return "(" expr(t, d - 1) ")." (t ~ /^i/ ? pick("is_negative is_positive") "()" : "is_power_of_two()")
}
function pat(   a) { a = r(200); return rand() < 0.5 ? a "" : a "..=" (a + r(50)) }
function arms(o, t, d,   a, b) {
  a = r(3); b = 3 + r(3)
  return a " => " expr(t, d) ", " b "..=" (b + 2) " => " expr(t, d) ", " (b + 3) " | " (b + 5) " => " expr(t, d) ", m if " cond(d) " => (m as " t "), _ => " expr(t, d)
}
function shape(d,   k) {
  k = r(3)
  if (k == 0) return "Dot"
  if (k == 1) return "Square(" expr("u16", d) ")"
  return "Rect { w: " expr("u16", d) ", h: " expr("u16", d) " }"
}
function declare(t, n, mut) { vn[++nv] = n; vt[nv] = t; vm[nv] = mut }
function mutable(   i, n, c) {
  for (i = 1; i <= nv; i++) if (vm[i]) c[++n] = i
  return n ? c[r(n) + 1] : 0
}
function stmts(d, ind, count,   i) { for (i = 0; i < count; i++) stmt(d, ind) }
function stmt(d, ind,   k, t, n, i, save, v, m) {
  k = r(d > 0 ? 14 : 6); t = ty(); save = nv
  if (k <= 1) { n = "v" ++id; m = rand() < 0.6; out(ind "let " (m ? "mut " : "") n ": " t " = " expr(t, 3) ";"); declare(t, n, m); return }
  if (k == 2 && (i = mutable())) { out(ind vn[i] " " pick("= += -= *= &= |= ^=") " " expr(vt[i], 3) ";"); return }
  if (k == 3) { out(ind "items.push(" expr("u32", 2) ");"); return }
  if (k == 4) { out(ind "let entry = " expr("u64", 2) ";"); out(ind "log.push(entry);"); return }
  if (k == 5) { n = "s" ++id; out(ind "let mut " n " = P { x: " expr("u32", 2) ", y: " expr("i16", 2) " };"); out(ind n ".bump(" expr("u32", 2) ");"); declare("u32", n ".x", 1); declare("i16", n ".y", 1); return }
  if (k == 6) {
    out(ind "if " cond(2) " {"); stmts(d - 1, ind "    ", 1 + r(3)); nv = save
    if (rand() < 0.5) { out(ind "} else {"); stmts(d - 1, ind "    ", 1 + r(2)); nv = save }
    out(ind "}"); return
  }
  if (k == 7) {
    n = "i" ++id; t = pick("u8 i8 u32 i32 usize")
    out(ind "for " n " in " (rand() < 0.5 ? "0" t ".." : "1" t "..=") (2 + r(6)) t (rand() < 0.2 ? "" : "") " {")
    declare(t, n, 0); inloop++; stmts(d - 1, ind "    ", 1 + r(3)); inloop--; nv = save; out(ind "}"); return
  }
  if (k == 8) {
    n = "w" ++id; out(ind "let mut " n " = 0u32;"); out(ind "while " n " < " (1 + r(5)) " {"); out(ind "    " n " += 1;")
    declare("u32", n, 0); inloop++; stmts(d - 1, ind "    ", 1 + r(3)); inloop--; nv = save; out(ind "}"); return
  }
  if (k == 9 && inloop) { out(ind "if " cond(2) " { " pick("break continue") "; }"); return }
  if (k == 10) {
    out(ind "match (Shape::" shape(2) ") {")
    out(ind "    Shape::Dot => {"); stmts(d - 1, ind "        ", 1); nv = save; out(ind "    }")
    n = "n" ++id; declare("u16", n, 0); out(ind "    Shape::Square(" n ") if " n " > " r(100) " => {"); stmts(d - 1, ind "        ", 2); nv = save; out(ind "    }")
    out(ind "    Shape::Square(_) => log.push(1),")
    n = "n" ++id; declare("u16", n, 0); out(ind "    Shape::Rect { h: " n ", .. } => {"); stmts(d - 1, ind "        ", 2); nv = save; out(ind "    }")
    out(ind "}"); return
  }
  if (k == 11) { n = "v" ++id; out(ind "let mut " n " = 0u64;"); out(ind "for it in items.iter() {"); out(ind "    " n " = " n ".wrapping_mul(31).wrapping_add(*it as u64);"); out(ind "}"); declare("u64", n, 1); return }
  if (k == 12) { n = "v" ++id; m = var(t); if (m != "") { out(ind "let " n " = { let tmp = " m "; " m ".wrapping_add(tmp) };"); declare(t, n, 0); return } }
  if (k == 13 && (i = mutable())) { t = vt[i]; out(ind "let by = " expr(t, 2) ";"); out(ind "swap_add_" t "(&mut " vn[i] ", by);"); return }
  out(ind "log.push(items.len() as u64);")
}
function out(s) { body = body s "\n" }
BEGIN {
  srand(seed)
  split("u8 u16 u32 u64 i8 i16 i32 i64 usize", T, " ")
  print "//! Random program, seed " seed "."
  print "#[derive(Clone, Copy)]\nenum Shape {\n    Dot,\n    Square(u16),\n    Rect { w: u16, h: u16 },\n}"
  print "struct P {\n    x: u32,\n    y: i16,\n}"
  print "impl P {\n    fn bump(&mut self, by: u32) {\n        self.x = self.x.wrapping_add(by);\n        self.y = self.y.wrapping_sub(by as i16);\n    }\n}"
  print "impl Shape {"
  for (i = 1; i <= 9; i++) { t = T[i]; print "    fn area_" t "(&self) -> " t " {\n        match *self {\n            Shape::Dot => 7,\n            Shape::Square(s) => (s as " t ").wrapping_mul(s as " t "),\n            Shape::Rect { w, h } => (w as " t ").wrapping_sub(h as " t "),\n        }\n    }" }
  print "}"
  for (i = 1; i <= 9; i++) {
    t = T[i]
    print "fn h" t "(a: " t ", b: " t ", log: &mut Vec<u64>) -> " t " {\n    log.push(a as u64);\n    if a > b {\n        return a.wrapping_sub(b);\n    }\n    b.wrapping_sub(a) ^ a\n}"
    print "fn swap_add_" t "(a: &mut " t ", b: " t ") {\n    let old = *a;\n    *a = old.wrapping_add(b);\n}"
  }
  for (f = 0; f < 4; f++) {
    body = ""; nv = 0; id = 0
    ret = ty()
    a = ty(); b = ty(); declare(a, "a", 0); declare(b, "b", 0)
    out("fn f" f "(log: &mut Vec<u64>, a: " a ", b: " b ") -> " ret " {")
    out("    let mut items: Vec<u32> = vec![" r(100) ", " r(100000) ", " r(7) "];")
    stmts(2, "    ", 5 + r(6))
    out("    " expr(ret, 4))
    out("}")
    printf "%s", body
    for (c = 0; c < 3; c++) calls = calls "    let v = f" f "(&mut log, " lit(a) ", " lit(b) ");\n    out.push_str(&format!(\"f" f " {}\\n\", v));\n"
  }
  print "pub fn run() -> String {\n    let mut out = String::new();\n    let mut log: Vec<u64> = Vec::new();"
  printf "%s", calls
  print "    for x in &log {\n        out.push_str(&format!(\"{} \", x));\n    }\n    out\n}"
}
