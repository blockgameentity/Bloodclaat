//@ gap: `{:?}` of an eyre::Report
use eyre::Result;
use eyre::eyre;

fn fails() -> Result<()> {
    Err(eyre!("no"))
}

fn main() {
    color_eyre::install().unwrap();
    if let Err(e) = fails() {
        println!("{e:?}");
    }
}
