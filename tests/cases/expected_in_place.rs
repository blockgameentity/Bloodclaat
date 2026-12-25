// An element taken to be there, changed where it lies: where it is not, the program stops.

use std::collections::HashMap;

struct Queue<P> {
    hold: Option<(u32, u64)>,
    log: Vec<u64>,
    last: Option<P>,
}

fn follow<P: Copy>(q: &mut Queue<P>, fence: u32, point: P) {
    q.log.push(u64::from(fence));
    q.last = Some(point);
}

struct Model<P> {
    queues: HashMap<u32, Queue<P>>,
    order: Vec<u32>,
}

impl<P: Copy> Model<P> {
    fn release_where(&mut self, ids: &[u32], point: Option<P>) -> u64 {
        for &id in ids {
            let q = self.queues.get_mut(&id).expect("listed queue");
            let fence = q.hold.take().map_or(0, |h| h.0);
            if let Some(p) = point {
                follow(q, fence, p);
            }
            self.order.push(id);
        }
        ids.len() as u64
    }
}

pub fn run() -> String {
    let mut m: Model<u8> = Model { queues: HashMap::new(), order: Vec::new() };
    for id in 0..3 {
        m.queues.insert(id, Queue { hold: Some((id + 10, 1)), log: Vec::new(), last: None });
    }
    let done = m.release_where(&[2, 0, 2], Some(7)) + m.release_where(&[1], None);
    let held = m.queues.values().filter(|q| q.hold.is_some()).count();
    format!("{done} {held} {:?} {:?} {:?}", m.queues[&2].log, m.queues[&2].last, m.order)
}
