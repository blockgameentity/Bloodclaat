//! Functions that find or add an element of a list and answer a `&mut` of it, written through.

pub struct Thread {
    id: u16,
    name: String,
    events: Vec<u32>,
    lost: u64,
}

pub struct Trace {
    threads: Vec<Thread>,
}

impl Trace {
    pub fn thread_mut(&mut self, id: u16) -> &mut Thread {
        if let Some(i) = self.threads.iter().position(|t| t.id == id) {
            return &mut self.threads[i];
        }
        self.threads.push(Thread { id, name: format!("thread-{id}"), events: Vec::new(), lost: 0 });
        self.threads.last_mut().expect("just pushed")
    }
}

fn add(trace: &mut Trace, id: u16, n: &str) -> Option<()> {
    trace.thread_mut(id).lost += n.parse::<u64>().ok()?;
    Some(())
}

pub fn run() -> String {
    let mut trace = Trace { threads: Vec::new() };
    trace.thread_mut(3).name = "main".to_string();
    trace.thread_mut(5).events.push(1);
    trace.thread_mut(3).events.extend([7, 8]);
    let a = add(&mut trace, 5, "40");
    let b = add(&mut trace, 9, "nine");
    let _ = add(&mut trace, 5, "2");
    let shown: Vec<String> = trace.threads.iter().map(|t| format!("{} {} {:?} {}", t.id, t.name, t.events, t.lost)).collect();
    format!("{a:?} {b:?} {}", shown.join(";"))
}
