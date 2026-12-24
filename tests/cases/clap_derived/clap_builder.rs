//! A stand-in for the part of clap a derive writes into.
pub mod derive {
    pub trait Args: Sized {
        fn name() -> &'static str;
        fn from_words(words: &[String]) -> Option<Self>;
    }

    pub trait Parser: Args {
        fn parse_words(words: &[String]) -> Option<Self> {
            println!("parsing {}", Self::name());
            Self::from_words(words)
        }
    }
}
