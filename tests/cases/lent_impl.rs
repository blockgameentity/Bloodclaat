mod shape {
    pub trait Section<R> {
        fn reader(&self) -> &R;

        fn part(&self, offset: u32) -> Result<Self, u32>
        where
            Self: Sized;
    }

    pub trait Named {
        fn id() -> u32;
    }
}

mod addr {
    #[derive(Debug, Clone, Copy)]
    pub struct Addr<R> {
        pub section: R,
    }

    impl<R> Addr<R> {
        pub fn map<T>(&self, borrow: impl FnOnce(&R) -> T) -> Addr<T> {
            Addr { section: borrow(&self.section) }
        }
    }

    impl<R: Clone> super::shape::Section<R> for Addr<R> {
        fn reader(&self) -> &R {
            &self.section
        }

        fn part(&self, offset: u32) -> Result<Self, u32> {
            Err(offset)
        }
    }

    impl<R> super::shape::Named for Addr<R> {
        fn id() -> u32 {
            3
        }
    }
}

use shape::Section;

#[derive(Debug, Clone)]
struct Name(Vec<u8>);

fn main() {
    let a = addr::Addr { section: Name(vec![4, 5]) };
    println!("{:?} {}", a.reader(), a.reader().0.len());
    let b = a.map(|n| n.0.len());
    println!("{} {:?}", b.section, a.part(7).err());
}
