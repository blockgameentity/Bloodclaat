// `cmp` of a tuple that holds references, a slice and another tuple, as icu_locale_core's
// `Extensions::total_cmp`.
use std::cmp::Ordering;

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Debug)]
struct Keywords(Vec<u32>);

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy, Debug)]
struct Language([u8; 3]);

struct Transform {
    lang: Option<Language>,
    fields: Keywords,
}

struct Extensions {
    attributes: Keywords,
    keywords: Keywords,
    transform: Transform,
    other: Vec<Keywords>,
}

impl Transform {
    fn as_tuple(&self) -> (Option<(Language, Option<Language>, &Keywords)>, &Keywords) {
        (self.lang.map(|l| (l, None, &self.fields)), &self.fields)
    }
}

impl Extensions {
    fn as_tuple(
        &self,
    ) -> (
        (&Keywords, &Keywords),
        (Option<(Language, Option<Language>, &Keywords)>, &Keywords),
        &[Keywords],
    ) {
        ((&self.attributes, &self.keywords), self.transform.as_tuple(), &self.other)
    }

    fn total_cmp(&self, other: &Self) -> Ordering {
        self.as_tuple().cmp(&other.as_tuple())
    }
}

fn made(a: u32, lang: Option<Language>, other: &[u32]) -> Extensions {
    Extensions {
        attributes: Keywords(vec![1, a]),
        keywords: Keywords(vec![]),
        transform: Transform { lang, fields: Keywords(vec![7]) },
        other: other.iter().map(|o| Keywords(vec![*o])).collect(),
    }
}

fn main() {
    let all = [
        made(1, None, &[]),
        made(2, None, &[]),
        made(1, Some(Language(*b"abc")), &[]),
        made(1, Some(Language(*b"abd")), &[]),
        made(1, None, &[4]),
        made(1, None, &[4, 1]),
    ];
    for a in &all {
        for b in &all {
            print!("{:?} ", a.total_cmp(b));
        }
        println!();
    }
}
