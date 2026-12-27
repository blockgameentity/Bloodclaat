//! Rows written into mapped memory: the slice comes out of an `Option` inside a closure called on the spot.
use std::alloc::{alloc_zeroed, Layout};
use std::ptr::NonNull;
use std::sync::Arc;

struct Heap {
    mapped: Option<NonNull<u8>>,
    size: u64,
}

impl Heap {
    fn pointer(&self) -> Option<NonNull<u8>> {
        self.mapped
    }
}

struct HostBuffer {
    heap: Heap,
}

impl Drop for HostBuffer {
    fn drop(&mut self) {
        if let Some(base) = self.heap.mapped.take() {
            println!("freed {}", unsafe { *base.as_ptr().add(5) });
            unsafe { std::alloc::dealloc(base.as_ptr(), Layout::from_size_align(self.heap.size as usize, 64).unwrap()) };
        }
    }
}

impl HostBuffer {
    unsafe fn bytes_mut(&self, offset: u64, len: u64) -> Option<&mut [u8]> {
        let base = self.heap.pointer()?;
        if offset.checked_add(len)? > self.heap.size {
            return None;
        }
        Some(unsafe { std::slice::from_raw_parts_mut(base.as_ptr().add(offset as usize), len as usize) })
    }
}

#[derive(Clone, Copy)]
struct Plan {
    size: u64,
    rows: u32,
    row_bytes: u64,
    pitch: u64,
    src_pitch: u64,
    src_first: u64,
}

impl Plan {
    fn is_contiguous(&self) -> bool {
        self.rows == 1 || self.row_bytes == self.pitch && self.pitch == self.src_pitch
    }
}

fn copy_rows(plan: &Plan, src: &[u8], dst: &mut [u8]) -> Option<()> {
    let size = usize::try_from(plan.size).ok()?;
    let first = usize::try_from(plan.src_first).ok()?;
    if dst.len() < size {
        return None;
    }
    if plan.is_contiguous() {
        jobs::nt_copy::copy_non_temporal(&mut dst[..size], src.get(first..first.checked_add(size)?)?);
        return Some(());
    }
    let (row, pitch, src_pitch) = (plan.row_bytes as usize, plan.pitch as usize, plan.src_pitch as usize);
    for r in 0..plan.rows as usize {
        let from = first.checked_add(r.checked_mul(src_pitch)?)?;
        let to = r * pitch;
        dst[to..to + row].copy_from_slice(src.get(from..from.checked_add(row)?)?);
    }
    Some(())
}

struct Job<'a> {
    plan: Plan,
    src: &'a [u8],
}

struct Staged {
    buffer: Arc<HostBuffer>,
    offset: u64,
}

fn copy(staged: &Staged, job: Job<'_>) -> Result<u64, String> {
    let written = (|| {
        let dst = unsafe { staged.buffer.bytes_mut(staged.offset, job.plan.size) }
            .ok_or_else(|| "the range is outside its buffer".to_owned())?;
        copy_rows(&job.plan, job.src, dst).ok_or_else(|| "the source is shorter than its rows".to_owned())
    })();
    written.and_then(|()| Ok(job.plan.size))
}

fn copy_levels(staged: &Staged, plans: &[(Plan, u64)], levels: &[(u32, &[u8])]) -> Result<(), String> {
    let written = (|| {
        for (&(plan, at), &(_, src)) in plans.iter().zip(levels) {
            let dst = unsafe { staged.buffer.bytes_mut(staged.offset + at, plan.size) }
                .ok_or_else(|| "the range is outside its buffer".to_owned())?;
            copy_rows(&plan, src, dst).ok_or_else(|| "the source is shorter than its rows".to_owned())?;
        }
        Ok::<(), String>(())
    })();
    written
}

fn read_back(staged: &Staged, sizes: &[u64]) -> Result<Vec<Vec<u8>>, String> {
    sizes
        .iter()
        .enumerate()
        .map(|(i, &n)| unsafe { staged.buffer.bytes_mut(i as u64 * 4, n) }.map(|s| s.to_vec()).ok_or_else(|| "not mapped".to_string()))
        .collect()
}

fn sum(staged: &Staged) -> u64 {
    unsafe { staged.buffer.bytes_mut(0, staged.buffer.heap.size) }.map_or(0, |s| s.iter().enumerate().map(|(i, b)| i as u64 * *b as u64).sum())
}

pub fn run() -> String {
    let mut out = String::new();
    let base = unsafe { alloc_zeroed(Layout::from_size_align(1024, 64).unwrap()) };
    let buffer = Arc::new(HostBuffer { heap: Heap { mapped: NonNull::new(base), size: 1024 } });
    let staged = Staged { buffer: Arc::clone(&buffer), offset: 5 };
    let bytes: Vec<u8> = (0..900u32).map(|i| (i * 31 ^ 0x5a) as u8).collect();
    let rows = Plan { size: 14, rows: 2, row_bytes: 4, pitch: 10, src_pitch: 6, src_first: 1 };
    let whole = Plan { size: 700, rows: 1, row_bytes: 700, pitch: 700, src_pitch: 700, src_first: 3 };
    out += &format!("{:?}\n", copy(&staged, Job { plan: rows, src: &bytes }));
    out += &format!("{:?} {}\n", read_back(&staged, &[24, 3, 5]), sum(&staged));
    out += &format!("{:?} {}\n", copy(&staged, Job { plan: whole, src: &bytes }), sum(&staged));
    out += &format!("{:?}\n", copy(&staged, Job { plan: whole, src: &bytes[..100] }));
    out += &format!("{:?}\n", copy(&staged, Job { plan: Plan { size: 1020, ..whole }, src: &bytes }));
    out += &format!("{:?} {}\n", copy_levels(&staged, &[(rows, 800), (whole, 7)], &[(0, &bytes[9..]), (1, &bytes)]), sum(&staged));
    out += &format!("{:?}\n", copy_levels(&staged, &[(rows, 1010)], &[(0, &bytes)]));
    let unmapped = Staged { buffer: Arc::new(HostBuffer { heap: Heap { mapped: None, size: 0 } }), offset: 0 };
    out += &format!("{:?} {:?}\n", copy(&unmapped, Job { plan: rows, src: &bytes }), read_back(&unmapped, &[1]));
    drop(staged);
    out += &format!("{}\n", Arc::strong_count(&buffer));
    out
}
