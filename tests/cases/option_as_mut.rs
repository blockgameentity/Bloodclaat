use std::collections::HashMap;

struct Slot {
    class: u32,
    hits: u32,
}

fn count(cur: &mut Option<(u32, u32)>, n: u32) {
    for i in 0..n {
        let Some((class, anon)) = cur.as_mut() else { continue };
        *class += i;
        *anon += 1;
    }
}

fn bump(table: &mut Vec<Option<Slot>>, index: usize) -> Option<u32> {
    let slot = table.get_mut(index)?.as_mut()?;
    slot.hits += 1;
    Some(slot.class + slot.hits)
}

fn drop_key(guard: &mut Option<HashMap<u32, u32>>, key: u32) -> Option<u32> {
    guard.as_mut()?.remove(&key)
}

fn raise(guard: &mut Option<HashMap<u32, u32>>, key: u32) -> Option<()> {
    let target = guard.as_mut()?.get_mut(&key)?;
    *target += 100;
    Some(())
}

fn main() {
    let mut cur = Some((1, 2));
    count(&mut cur, 4);
    count(&mut None, 2);
    println!("{cur:?}");
    let mut table = vec![Some(Slot { class: 10, hits: 0 }), None];
    println!("{:?} {:?} {:?}", bump(&mut table, 0), bump(&mut table, 1), bump(&mut table, 2));
    println!("{:?}", bump(&mut table, 0));
    let mut guard = Some(HashMap::from([(1, 1), (2, 2)]));
    println!("{:?} {:?}", raise(&mut guard, 1), raise(&mut guard, 7));
    println!("{:?} {:?}", drop_key(&mut guard, 1), drop_key(&mut guard, 1));
    let mut none = None;
    println!("{:?} {:?}", raise(&mut none, 1), guard.map(|g| g.len()));
}
