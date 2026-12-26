// The calls regex-syntax's two visitors get, in order, and where an error ends the walk. The walk is
// written by hand for version 0.8.12 (see emit/system.blood).
//@ gaps-in: regex-syntax
mod of_ast;
mod of_hir;

fn main() {
    of_hir::run_all();
    of_ast::run_all();
}
