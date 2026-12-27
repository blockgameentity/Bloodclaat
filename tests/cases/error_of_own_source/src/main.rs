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
    #[error("disk: {0:?}")]
    Disk(#[from] std::io::Error),
}

/// An error over whatever a caller's own function fails with.
#[derive(Debug, thiserror::Error)]
enum Resolve<E> {
    #[error(transparent)]
    Own(#[from] Error),
    #[error("cannot resolve {name}: {error}")]
    Given { name: String, error: E },
}

fn main() {
    let errors = [
        Error::Parse { at: Place { line: 4 }, source: Unit("ell".to_string()) },
        Error::Bare(Unit("yard".to_string())),
        Error::Maybe { source: Some(Unit("rod".to_string())) },
        Error::Maybe { source: None },
        Error::Old(older::Order::Unfilled(7, older::Stock("nails".to_string()))),
        std::io::Error::new(std::io::ErrorKind::Other, "full").into(),
    ];
    for e in &errors {
        match e.source() {
            Some(s) => println!("{e}; caused by {s}"),
            None => println!("{e}"),
        }
    }
    let given: Resolve<u32> = Resolve::Given { name: "yard".to_string(), error: 7 };
    let own: Resolve<u32> = Error::Bare(Unit("mile".to_string())).into();
    for e in [given, own] {
        println!("{e}; {}", e.source().is_some());
    }
    println!("{}", Resolve::Given { name: "ell".to_string(), error: Unit("rod".to_string()) });
}
