//@ gap: RawBorrow
// A struct found again by its address that is written through a reference after the address went out.
#[derive(Debug)]
pub struct Site { pub name: String, pub hits: u32 }

fn note(site: &Site) -> usize { site as *const Site as usize }

fn hit(site: &mut Site) { site.hits += 1; }

fn hits(at: usize) -> u32 { unsafe { (*(at as *const Site)).hits } }

fn main() {
    let site = Box::leak(Box::new(Site { name: "one".to_string(), hits: 0 }));
    let at = note(site);
    hit(site);
    println!("{} {}", hits(at), site.name);
}
