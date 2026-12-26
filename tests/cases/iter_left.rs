//@ gap: early: address of a list's elements
//@ gap: Odd.eq: effects in a trait method
use std::collections::BTreeMap;

fn total(x: impl Iterator<Item = u32>) -> u32 {
    let mut sum = 0;
    for v in x {
        sum += v;
    }
    sum
}

fn unknown() -> u32 {
    let mut m = BTreeMap::new();
    m.insert(1u32, 2u32);
    for v in m.iter_mut() {
        *v.1 += 1;
    }
    m[&1]
}

/// Handed a chain and stubbed for what stands beside it.
fn early(v: &[u32], by: u32) -> u32 {
    let wide = [by as u128, 0];
    total(v.iter().map(|x| {
        println!("early {x}");
        x * by
    })) + unsafe { *(wide.as_ptr().cast::<u8>().add(4).cast::<u32>()) }
}

/// Handed a chain and stubbed for what it calls.
fn late(v: &[u32], by: u32) -> u32 {
    total(v.iter().map(|x| {
        println!("late {x}");
        x * by
    })) + early(v, by)
}

struct Odd {
    v: Vec<u32>,
}

/// Stubbed only at the end: a trait of Blood keeps the method pure.
impl PartialEq for Odd {
    fn eq(&self, other: &Odd) -> bool {
        total(self.v.iter().map(|x| {
            println!("eq {x}");
            x * 2
        })) == other.v.len() as u32
    }
}

fn main() {
    let odd = Odd { v: vec![1] };
    println!("{}", odd == odd);
    println!("{}", unknown());
    println!("{}", late(&[1, 2, 3], 2));
}
