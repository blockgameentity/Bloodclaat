// A method `to_owned` of a struct alone, which is not what every value has by that name, as that of `DnsName`.
#[derive(Clone, Debug, PartialEq)]
enum Inner<'a> { Lent(&'a str), Own(String) }
#[derive(Clone, Debug, PartialEq)]
pub struct Name<'a>(Inner<'a>);

impl Name<'_> {
    pub fn to_owned(&self) -> Name<'static> {
        Name(Inner::Own(match &self.0 { Inner::Lent(s) => s.to_string(), Inner::Own(s) => s.clone() }))
    }
}

#[derive(Debug)]
pub struct Value { sni: Option<Name<'static>>, n: u32 }

impl Value {
    fn new(sni: Option<&Name<'_>>, n: u32) -> Self { Self { sni: sni.map(|d| d.to_owned()), n } }
}

pub struct Data { sni: Option<Name<'static>> }
pub struct Context<'a> { data: &'a mut Data }

fn value(cx: &Context<'_>, n: u32) -> Value {
    let v = Value::new(cx.data.sni.as_ref(), n);
    v
}

pub fn run() -> String {
    let text = String::from("example.org");
    let mut d = Data { sni: Some(Name(Inner::Lent("a.b")).to_owned()) };
    let one = { let cx = Context { data: &mut d }; value(&cx, 1) };
    d.sni = None;
    let two = { let cx = Context { data: &mut d }; value(&cx, 2) };
    let lent = Name(Inner::Lent(&text));
    let three = Value::new(Some(&lent), 3);
    format!("{one:?} {two:?} {three:?} {}", one.sni == three.sni)
}
