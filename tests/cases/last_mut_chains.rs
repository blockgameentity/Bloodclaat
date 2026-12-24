struct Group {
    buffer: u32,
    len: u64,
    device: Option<u64>,
    members: Vec<u32>,
}

fn group(input: &[(u32, u64, Option<u64>)]) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    for (i, &(buffer, len, device)) in input.iter().enumerate() {
        if let Some(g) = out.last_mut()
            && g.buffer == buffer
            && g.device.zip(device).is_none_or(|(d, n)| d + g.len == n)
            && g.device.is_some() == device.is_some()
        {
            g.len += len;
            g.members.push(i as u32);
            continue;
        }
        out.push(Group { buffer, len, device, members: vec![i as u32] });
    }
    out
}

fn merged(ranges: &[(u64, u64, u64)]) -> Vec<(u64, u64, u64)> {
    let mut out: Vec<(u64, u64, u64)> = Vec::new();
    for &r in ranges {
        if let Some(last) = out.last_mut()
            && last.0.checked_add(last.2) == Some(r.0)
            && if last.1 == 0 {
                r.1 == 0
            } else {
                r.1 != 0 && last.1 + last.2 == r.1
            }
        {
            last.2 += r.2;
        } else {
            out.push(r);
        }
    }
    out
}

struct Walk {
    segs: Vec<(u32, [u64; 2])>,
}

impl Walk {
    fn sched(&mut self, ns: u64, shares: Option<(u64, u64)>) {
        if let (Some((run, runnable)), Some(s)) = (shares, self.segs.last_mut()) {
            s.1 = [ns * run, ns * runnable];
        }
    }
}

fn main() {
    for g in group(&[(1, 4, Some(0)), (1, 4, Some(4)), (1, 4, Some(9)), (2, 1, None), (2, 1, None)]) {
        println!("{} {} {:?} {:?}", g.buffer, g.len, g.device, g.members);
    }
    println!("{:?}", merged(&[(0, 0, 4), (4, 0, 4), (10, 5, 1), (11, 6, 2), (20, 0, 1)]));
    let mut w = Walk { segs: vec![] };
    w.sched(1, Some((2, 3)));
    w.segs.push((7, [0, 0]));
    w.sched(5, Some((2, 3)));
    w.sched(9, None);
    println!("{:?}", w.segs);
}
