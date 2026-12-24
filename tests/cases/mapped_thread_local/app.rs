use std::cell::RefCell;
use std::sync::Arc;
use thread_local::ThreadLocal;

#[derive(Default)]
struct Stack {
    ids: Vec<u64>,
    pushed: u32,
}

impl Stack {
    fn push(&mut self, id: u64) {
        self.ids.push(id);
        self.pushed += 1;
    }
}

struct Registry {
    current: ThreadLocal<RefCell<Stack>>,
    levels: ThreadLocal<RefCell<Vec<u64>>>,
}

impl Registry {
    fn enter(&self, id: u64) {
        self.current.get_or_default().borrow_mut().push(id);
    }

    fn exit(&self) -> Option<u64> {
        if let Some(stack) = self.current.get() {
            return stack.borrow_mut().ids.pop();
        }
        None
    }

    fn show(&self, who: &str) {
        let Some(stack) = self.current.get() else {
            println!("{who}: nothing");
            return;
        };
        let stack = stack.borrow();
        println!("{who}: {:?} after {}", stack.ids, stack.pushed);
    }
}

fn main() {
    let registry = Arc::new(Registry { current: ThreadLocal::new(), levels: ThreadLocal::default() });
    registry.show("main");
    println!("exit: {:?}", registry.exit());
    registry.enter(1);
    registry.enter(2);
    registry.show("main");

    let levels = registry.levels.get_or_default();
    levels.borrow_mut().push(7);
    registry.levels.get_or_default().borrow_mut().push(8);
    for level in &*levels.borrow() {
        println!("level {level}");
    }

    let other = Arc::clone(&registry);
    std::thread::spawn(move || {
        other.show("spawned");
        other.enter(3);
        other.show("spawned");
        println!("levels: {}", other.levels.get().is_some());
    })
    .join()
    .unwrap();

    println!("exit: {:?}", registry.exit());
    registry.show("main");
}
