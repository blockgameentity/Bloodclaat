use std::cell::RefCell;

thread_local! {
    static BUF: RefCell<String> = RefCell::new(String::new());
}

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn written(n: u32) {
    BUF.with(|cell| {
        {
            let mark = Noisy(n);
            let mut a;
            let mut b;
            let buf = match n {
                0 => {
                    b = String::new();
                    &mut b
                }
                _ => {
                    a = cell.borrow_mut();
                    &mut *a
                }
            };
            buf.push('x');
            println!("{} {}", mark.0, buf);
        }
        println!("after {}", cell.borrow().len());
    });
}

fn main() {
    written(1);
    written(0);
    written(2);
}
