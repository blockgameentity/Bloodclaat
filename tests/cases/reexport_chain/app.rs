// The types reach this crate through two re-exports, the second of a crate under another name,
// so rustc prints them as `top::kit::..`, by the crate's own name. `clock` is `std::time`.
use clock::Duration;
use top::core::layout::Node;
use top::core::{Element, Shown};

struct Panel {
    body: Element,
    nodes: Vec<Node>,
    shown: Box<dyn Shown>,
    wait: Duration,
}

fn widen(e: &Element) -> Element {
    Element::new((e.size * 2).min(top::core::WIDEST))
}

pub fn run() -> String {
    let panel = Panel {
        body: top::core::element(),
        nodes: vec![Node(1), Node(2)],
        shown: Box::new(Element::new(7)),
        wait: Duration::from_millis(1500),
    };
    let wide = widen(&panel.body);
    let sum: u32 = panel.nodes.iter().map(|n| n.0).sum();
    format!("{} {} {} {}", wide.size, sum, panel.shown.show(), panel.wait.as_secs())
}
