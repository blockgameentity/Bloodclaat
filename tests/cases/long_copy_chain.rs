//! A chain of generic functions longer than copies were once followed: each copy asks for the
//! next only when it is written, as the deserializers of nested types ask for one another.
use std::fmt::Write;

trait Show {
    fn show<W: Write>(&self, out: &mut W);
}

struct Stage(u32);

impl Show for Stage {
    fn show<W: Write>(&self, out: &mut W) {
        let _ = write!(out, "stage {}", self.0);
    }
}

fn step0<T: Show>(t: &T, depth: u32) -> String {
    step1(t, depth + 1)
}

fn step1<T: Show>(t: &T, depth: u32) -> String {
    step2(t, depth + 1)
}

fn step2<T: Show>(t: &T, depth: u32) -> String {
    step3(t, depth + 1)
}

fn step3<T: Show>(t: &T, depth: u32) -> String {
    step4(t, depth + 1)
}

fn step4<T: Show>(t: &T, depth: u32) -> String {
    step5(t, depth + 1)
}

fn step5<T: Show>(t: &T, depth: u32) -> String {
    step6(t, depth + 1)
}

fn step6<T: Show>(t: &T, depth: u32) -> String {
    step7(t, depth + 1)
}

fn step7<T: Show>(t: &T, depth: u32) -> String {
    step8(t, depth + 1)
}

fn step8<T: Show>(t: &T, depth: u32) -> String {
    step9(t, depth + 1)
}

fn step9<T: Show>(t: &T, depth: u32) -> String {
    step10(t, depth + 1)
}

fn step10<T: Show>(t: &T, depth: u32) -> String {
    step11(t, depth + 1)
}

fn step11<T: Show>(t: &T, depth: u32) -> String {
    step12(t, depth + 1)
}

fn step12<T: Show>(t: &T, depth: u32) -> String {
    step13(t, depth + 1)
}

fn step13<T: Show>(t: &T, depth: u32) -> String {
    step14(t, depth + 1)
}

fn step14<T: Show>(t: &T, depth: u32) -> String {
    step15(t, depth + 1)
}

fn step15<T: Show>(t: &T, depth: u32) -> String {
    step16(t, depth + 1)
}

fn step16<T: Show>(t: &T, depth: u32) -> String {
    step17(t, depth + 1)
}

fn step17<T: Show>(t: &T, depth: u32) -> String {
    step18(t, depth + 1)
}

fn step18<T: Show>(t: &T, depth: u32) -> String {
    step19(t, depth + 1)
}

fn step19<T: Show>(t: &T, depth: u32) -> String {
    step20(t, depth + 1)
}

fn step20<T: Show>(t: &T, depth: u32) -> String {
    step21(t, depth + 1)
}

fn step21<T: Show>(t: &T, depth: u32) -> String {
    step22(t, depth + 1)
}

fn step22<T: Show>(t: &T, depth: u32) -> String {
    step23(t, depth + 1)
}

fn step23<T: Show>(t: &T, depth: u32) -> String {
    step24(t, depth + 1)
}

fn step24<T: Show>(t: &T, depth: u32) -> String {
    step25(t, depth + 1)
}

fn step25<T: Show>(t: &T, depth: u32) -> String {
    step26(t, depth + 1)
}

fn step26<T: Show>(t: &T, depth: u32) -> String {
    step27(t, depth + 1)
}

fn step27<T: Show>(t: &T, depth: u32) -> String {
    step28(t, depth + 1)
}

fn step28<T: Show>(t: &T, depth: u32) -> String {
    step29(t, depth + 1)
}

fn step29<T: Show>(t: &T, depth: u32) -> String {
    step30(t, depth + 1)
}

fn step30<T: Show>(t: &T, depth: u32) -> String {
    step31(t, depth + 1)
}

fn step31<T: Show>(t: &T, depth: u32) -> String {
    step32(t, depth + 1)
}

fn step32<T: Show>(t: &T, depth: u32) -> String {
    step33(t, depth + 1)
}

fn step33<T: Show>(t: &T, depth: u32) -> String {
    step34(t, depth + 1)
}

fn step34<T: Show>(t: &T, depth: u32) -> String {
    step35(t, depth + 1)
}

fn step35<T: Show>(t: &T, depth: u32) -> String {
    step36(t, depth + 1)
}

fn step36<T: Show>(t: &T, depth: u32) -> String {
    step37(t, depth + 1)
}

fn step37<T: Show>(t: &T, depth: u32) -> String {
    step38(t, depth + 1)
}

fn step38<T: Show>(t: &T, depth: u32) -> String {
    step39(t, depth + 1)
}

fn step39<T: Show>(t: &T, depth: u32) -> String {
    step40(t, depth + 1)
}

fn step40<T: Show>(t: &T, depth: u32) -> String {
    let mut out = String::new();
    t.show(&mut out);
    format!("{out} at {depth}")
}

pub fn run() -> String {
    step0(&Stage(6), 0)
}
