// An impl for `&T` that hands its arguments on in another order answers otherwise than the one for `T`.
//@ gap: implementation of Less for a reference
trait Less
{
    fn less(&self, a: u32, b: u32) -> bool; }
struct Up;
impl Less for Up
{
    fn less(&self, a: u32, b: u32) -> bool { a < b }
}
impl<T: Less> Less for &T
{
    fn less(&self, a: u32, b: u32) -> bool { (**self).less(b, a) }
}
fn ask<L: Less>(l: L) -> bool { l.less(1, 2) }
fn main() { println!("{} {}", ask(Up), ask(&Up)); }
