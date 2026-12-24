mod poly {
    pub trait IsTerminal {
        fn is_term(&self) -> bool;
    }

    macro_rules! impl_is_terminal {
        ($($t:ty),*) => {$(
            impl IsTerminal for $t {
                fn is_term(&self) -> bool {
                    std::io::IsTerminal::is_terminal(self)
                }
            }
        )*}
    }

    impl_is_terminal!(std::io::Stdin, std::io::Stdout, std::io::Stderr);
}

trait Raw {
    fn raw(&self) -> bool;
}

impl Raw for std::io::Stdout {
    fn raw(&self) -> bool {
        poly::IsTerminal::is_term(self)
    }
}

impl Raw for std::io::Stderr {
    fn raw(&self) -> bool {
        poly::IsTerminal::is_term(self)
    }
}

fn main() {
    println!("{}", Raw::raw(&std::io::stdout()));
    println!("{}", poly::IsTerminal::is_term(&std::io::stdin()));
}
