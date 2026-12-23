struct Layout {
    element: Option<usize>,
}

trait Known {
    const LAYOUT: Layout = Layout { element: None };
}

impl Known for u32 {}

macro_rules! static_assert {
    ($t:ident => $condition:expr) => {{
        trait StaticAssert {
            const ASSERT: bool;
        }
        impl<$t: ?Sized + Known> StaticAssert for $t {
            const ASSERT: bool = {
                {
                    assert!($condition, "cannot call this");
                }
                $condition
            };
        }
        assert!(<$t as StaticAssert>::ASSERT);
    }};
}

fn checked<T: Known>(x: u32) -> u32 {
    static_assert!(T => {
        let empty = match T::LAYOUT.element {
            None => false,
            Some(size) => size == 0,
        };
        !empty
    });
    static_assert!(T => core::mem::size_of::<u32>() <= 8);
    x + 1
}

pub fn run() -> String {
    format!("{}", checked::<u32>(1))
}
