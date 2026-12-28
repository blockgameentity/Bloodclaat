//@ gap: Zone.UTC: a list written out that a struct lends beyond the function
//@ gap: oid: a list written out that a struct lends beyond the function
//@ gap: component: a list written out that a struct lends beyond the function
// A constant that lends lists in a struct, as chrono's `TimeZoneRef::UTC`, and an enum answered so, as time's `parse_component`.
#[derive(Debug, Clone, Copy)]
struct Local {
    offset: i32,
}
impl Local {
    const UTC: Local = Local { offset: 0 };
}
#[derive(Debug, Clone, Copy)]
struct Zone<'a> {
    changes: &'a [i64],
    types: &'a [Local],
    rule: &'a Option<u8>,
}
impl<'a> Zone<'a> {
    const UTC: Zone<'static> = Zone {
        changes: &[],
        types: &[Local::UTC],
        rule: &None,
    };
    fn utc() -> Zone<'static> {
        Zone::UTC
    }
    fn first(&self) -> i64 {
        self.changes
            .first()
            .copied()
            .unwrap_or(self.types[0].offset as i64)
    }
}
#[derive(Clone, Debug)]
enum Lent<'a> {
    Number(u8),
    All(&'a [Lent<'a>]),
}
fn component(c: u8) -> Result<Lent<'static>, u8> {
    Ok(match c {
        b'n' => Lent::Number(1),
        b'c' => Lent::All(&[Lent::Number(2), Lent::Number(3)]),
        _ => return Err(c),
    })
}
const TAG: u8 = 6;
#[derive(Debug)]
struct Input<'a> {
    value: &'a [u8],
    at: usize,
}
fn oid(at: usize) -> Input<'static> {
    Input {
        value: &[43, TAG],
        at,
    }
}
fn main() {
    println!("{:?}", oid(1));
    let types = vec![Local { offset: 3 }];
    println!(
        "{}",
        Zone {
            changes: &[],
            types: &types,
            rule: &Some(1)
        }
        .first()
    );
    println!("{:?}", Zone::utc());
    let all = [Lent::Number(4)];
    println!(
        "{:?} {:?} {:?}",
        component(b'c'),
        component(b'n'),
        Lent::All(&all)
    );
}
