//! A module and a function of one name: the module's types are not declared in the function.
mod outer {
    pub mod book {
        pub struct Book {
            pub pages: u32,
        }
        impl Default for Book {
            fn default() -> Self {
                Book { pages: 3 }
            }
        }
        impl Book {
            pub fn turn(&mut self) -> u32 {
                self.pages -= 1;
                self.pages
            }
        }
    }

    pub fn book(n: u32) -> u32 {
        struct Local {
            n: u32,
        }
        let l = Local { n: n + 1 };
        let mut b = book::Book::default();
        b.pages += l.n;
        b.turn()
    }
}

pub fn run() -> String {
    let mut b = outer::book::Book { pages: 9 };
    format!("{} {} {}\n", outer::book(4), b.turn(), b.pages)
}
