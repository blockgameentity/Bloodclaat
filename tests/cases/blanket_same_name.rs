//! A blanket over a bound written for two structs of one name in two modules, its method a function
//! of its own, as x11rb's `TryParseFd` for the `NotifyEvent` of two extensions.

mod parse {
    pub trait TryParse: Sized {
        fn try_parse(value: &[u8]) -> Option<(Self, &[u8])>;
    }

    pub trait TryParseFd: Sized {
        fn try_parse_fd<'a>(value: &'a [u8], fds: &mut Vec<u8>) -> Option<(Self, &'a [u8])>;
    }

    impl<T: TryParse> TryParseFd for T {
        fn try_parse_fd<'a>(value: &'a [u8], _: &mut Vec<u8>) -> Option<(Self, &'a [u8])> {
            T::try_parse(value)
        }
    }
}

mod shape {
    pub struct NotifyEvent {
        pub kind: u8,
    }

    impl super::parse::TryParse for NotifyEvent {
        fn try_parse(value: &[u8]) -> Option<(Self, &[u8])> {
            let first = *value.first()?;
            Some((NotifyEvent { kind: first }, &value[1..]))
        }
    }
}

mod randr {
    pub struct NotifyEvent {
        pub sub_code: u8,
    }

    impl super::parse::TryParse for NotifyEvent {
        fn try_parse(value: &[u8]) -> Option<(Self, &[u8])> {
            let first = *value.first()?;
            Some((NotifyEvent { sub_code: first + 100 }, &value[1..]))
        }
    }
}

/// An impl with an effect: the methods of the trait are then functions of their own.
struct Loud;

impl parse::TryParseFd for Loud {
    fn try_parse_fd<'a>(value: &'a [u8], _: &mut Vec<u8>) -> Option<(Self, &'a [u8])> {
        eprintln!("loud");
        Some((Loud, value))
    }
}


pub fn run() -> String {
    use parse::{TryParse, TryParseFd};
    let bytes = [1u8, 2, 3];
    let mut fds = Vec::new();
    let mut out = String::new();
    if let Some((Loud, rest)) = Loud::try_parse_fd(&bytes, &mut fds) {
        out += &format!("loud {}; ", rest.len());
    }
    // The blanket is written for both `NotifyEvent`s, which have values here.
    if let Some((event, rest)) = shape::NotifyEvent::try_parse(&bytes) {
        out += &format!("shape {} {}; ", event.kind, rest.len());
    }
    if let Some((event, rest)) = randr::NotifyEvent::try_parse(&bytes[1..]) {
        out += &format!("randr {} {}", event.sub_code, rest.len());
    }
    out
}
