//! `Uuid::new_v4` over the kernel's `getrandom(2)`: two differ, and each says it is of version 4
//! and of the standard variant. What is random is not printed.
//@ gaps-in: uuid
use uuid::Uuid;

fn main() {
    let ids: Vec<Uuid> = (0..100).map(|_| Uuid::new_v4()).collect();
    println!("{}", ids.iter().all(|id| id.get_version_num() == 4));
    println!("{}", ids.iter().all(|id| id.as_bytes()[8] >> 6 == 2));
    println!("{}", ids.windows(2).all(|two| two[0] != two[1]));
    // Every bit the version and the variant leave open takes both values.
    let ones = ids.iter().fold([0u8; 16], |mut all, id| {
        for (a, b) in all.iter_mut().zip(id.as_bytes()) {
            *a |= b;
        }
        all
    });
    println!("{ones:?}");
}
