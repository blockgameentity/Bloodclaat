//! Elements of one half of a slice split in two, written while the half is walked beside another
//! slice, and handed on as `&mut` to a function.
fn adc(carry: u32, a: u32, b: u32, out: &mut u32) -> u32 {
    let sum = a + b + carry;
    *out = sum % 10;
    sum / 10
}

fn add(a: &mut [u32], b: &[u32]) -> u32 {
    let mut carry = 0;
    let (a_lo, a_hi) = a.split_at_mut(b.len());
    for (a, b) in a_lo.iter_mut().zip(b) {
        carry = adc(carry, *a, *b, a);
    }
    if carry != 0 {
        for a in a_hi {
            carry = adc(carry, *a, 0, a);
            if carry == 0 {
                break;
            }
        }
    }
    carry
}

fn main() {
    let mut a = vec![9, 9, 9, 9, 1];
    let carry = add(&mut a, &[1, 2, 3]);
    println!("{carry} {a:?}");
}
