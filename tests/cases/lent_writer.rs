use std::fmt::{self, Write};

trait Hex {
    fn hex<W: Write>(&self, writer: W) -> fmt::Result;
}

impl Hex for u32 {
    fn hex<W: Write>(&self, mut writer: W) -> fmt::Result {
        write!(writer, "{:x}", self)
    }
}

fn prefixed<W: Write>(x: u32, mut writer: W) -> fmt::Result {
    writer.write_str("0x")?;
    x.hex(&mut writer)?;
    writer.write_str(",")?;
    x.hex(writer)
}

fn both(mut writer: impl Write) -> fmt::Result {
    prefixed(26, &mut writer)?;
    prefixed(27, writer)
}

pub fn run() -> String {
    let mut s = String::new();
    let ok = both(&mut s).is_ok() && prefixed(1, String::new()).is_ok();
    format!("{s} {ok}")
}
