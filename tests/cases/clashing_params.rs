// A default method's parameters and its trait's keep their meaning when the impl block names its own alike.
trait Named {
    fn name() -> &'static str;
    fn make(n: u32) -> Self;
    fn number(&self) -> u32;
}

struct Button(u32);
struct Widget(u32);

impl Named for Button {
    fn name() -> &'static str {
        "button"
    }
    fn make(n: u32) -> Self {
        Button(n)
    }
    fn number(&self) -> u32 {
        self.0
    }
}

impl Named for Widget {
    fn name() -> &'static str {
        "widget"
    }
    fn make(n: u32) -> Self {
        Widget(n)
    }
    fn number(&self) -> u32 {
        self.0
    }
}

trait Cast: Named + Sized {
    fn upcast<T: Named>(self) -> T {
        self.unsafe_cast()
    }

    fn unsafe_cast<T: Named>(self) -> T {
        println!("{} as {}", Self::name(), T::name());
        T::make(self.number())
    }
}

impl<T: Named> Cast for T {}

trait Shows<T: std::fmt::Debug> {
    fn show<U: Named>(&self, v: T) -> String {
        format!("{:?} {}", v, U::name())
    }
}

struct Holder;

impl<T: std::fmt::Debug> Shows<Vec<T>> for Holder {}

pub fn run() -> String {
    let w: Widget = Button(7).upcast();
    let b: Button = Widget(8).unsafe_cast::<Button>();
    let h = <Holder as Shows<Vec<u8>>>::show::<Button>(&Holder, vec![3u8]);
    format!("{} {} {}\n", w.0, b.0, h)
}
