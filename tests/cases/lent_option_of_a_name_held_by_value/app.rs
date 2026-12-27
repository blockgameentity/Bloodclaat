// A name that lends or owns its text, kept in an Option and lent through `as_ref` to what keeps a copy, as rustls' sni.
use names::Name;
#[derive(Debug, Default)]
pub struct Data { sni: Option<Name<'static>>, more: Vec<u8> }
pub struct Context<'a> { data: &'a mut Data, id: u32 }
pub struct Home { of: Option<Name<'static>>, floor: u8 }
pub struct Place { at: &'static Home }
static HOME: Home = Home { of: None, floor: 7 };
#[derive(Debug)]
pub struct Session { sni: Option<Name<'static>>, version: u16, more: Vec<u8> }
impl Session {
    pub fn new(sni: Option<&Name<'_>>, version: u16, more: Vec<u8>) -> Self { Session { sni: sni.map(|n| n.to_owned()), version, more } }
}
fn session(cx: &Context<'_>, version: u16) -> Session {
    let mut v = Session::new(cx.data.sni.as_ref(), version, cx.data.more.clone());
    if cx.id > 1 { v.version += 1; }
    v
}
fn made(data: &mut Data, id: u32) -> Session { let cx = Context { data, id }; session(&cx, 3) }
pub fn run() -> String {
    let mut d = Data { sni: Name::try_from("Example.com").ok().map(|n| n.to_owned()), more: vec![1] };
    let mut e = Data::default();
    let a = made(&mut d, 2);
    let b = made(&mut e, 1);
    let p = Place { at: &HOME };
    format!("{a:?} {b:?} {} {} {}", a.sni == d.sni, d.sni.as_ref().map(|n| n.as_ref().len()).unwrap_or(0) + a.more.len(), p.at.floor as usize + p.at.of.is_some() as usize)
}
