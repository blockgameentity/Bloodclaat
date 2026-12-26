//! What thiserror's derive writes for a `source` that is an error of the program's own, and for a
//! message that shows such a value or one of a type shown by hand.
//@ gaps-in: thiserror

use std::error::Error as _;
use std::fmt;

#[derive(Debug, thiserror::Error)]
#[error("no unit named {0}")]
struct Unit(String);

struct Place {
    line: u32,
}

impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}", self.line)
    }
}

impl fmt::Debug for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Place({})", self.line)
    }
}

#[derive(Debug, thiserror::Error)]
enum Error {
    #[error("at {at}: {source}")]
    Parse { at: Place, source: Unit },
    #[error("{0}")]
    Bare(#[source] Unit),
    #[error("maybe")]
    Maybe { source: Option<Unit> },
    #[error("old stock: {0}")]
    Old(#[source] older::Order),
}

fn main() {
    let errors = [
        Error::Parse { at: Place { line: 4 }, source: Unit("ell".to_string()) },
        Error::Bare(Unit("yard".to_string())),
        Error::Maybe { source: Some(Unit("rod".to_string())) },
        Error::Maybe { source: None },
        Error::Old(older::Order::Unfilled(7, older::Stock("nails".to_string()))),
    ];
    for e in &errors {
        match e.source() {
            Some(s) => println!("{e}; caused by {s}"),
            None => println!("{e}"),
        }
    }
}
