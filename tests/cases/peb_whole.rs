// The loader's PEB, made once behind a OnceLock, with lists that point at themselves and texts written later.
use std::sync::OnceLock;
#[repr(C)]
pub struct Entry { pub flink: *mut Entry, pub blink: *mut Entry }
#[repr(C)]
pub struct Ldr { pub length: u32, pub initialized: u8, pub one: Entry, pub two: Entry }
#[repr(C)]
pub struct Text { pub length: u16, pub maximum_length: u16, pub buffer: *mut u16 }
#[repr(C)]
pub struct Params { pub maximum_length: u32, pub length: u32, pub flags: u32, pub image: Text, pub line: Text, pub environment: *mut u16 }
#[repr(C)]
pub struct Peb { pub ldr: *mut Ldr, pub params: *mut Params, pub major: u32, pub minor: u32, pub cpus: u32, pub base: usize }

struct Leaked<T>(*mut T);
unsafe impl<T> Send for Leaked<T> {}
unsafe impl<T> Sync for Leaked<T> {}
static PEB: OnceLock<Leaked<Peb>> = OnceLock::new();

pub(crate) unsafe fn zeroed<T>() -> Box<T> {
    let layout = std::alloc::Layout::new::<T>();
    unsafe {
        let p = std::alloc::alloc_zeroed(layout).cast::<T>();
        if p.is_null() { std::alloc::handle_alloc_error(layout) }
        Box::from_raw(p)
    }
}

pub fn peb() -> *mut Peb {
    PEB.get_or_init(|| {
        let peb: &mut Peb = Box::leak(unsafe { zeroed() });
        let ldr: &mut Ldr = Box::leak(unsafe { zeroed() });
        ldr.length = size_of::<Ldr>() as u32;
        ldr.initialized = 1;
        for list in [&mut ldr.one, &mut ldr.two] {
            let at: *mut Entry = list;
            *list = Entry { flink: at, blink: at };
        }
        peb.ldr = ldr;
        let params: &mut Params = Box::leak(unsafe { zeroed() });
        params.maximum_length = size_of::<Params>() as u32;
        params.length = params.maximum_length;
        params.flags = 1;
        params.environment = Box::leak(Box::new([0u16; 2])).as_mut_ptr();
        peb.params = params;
        peb.cpus = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
        (peb.major, peb.minor) = (10, 0);
        Leaked(peb)
    })
    .0
}

fn unicode(text: &str) -> Text {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let bytes = (wide.len() - 1) * 2;
    Text { length: bytes.min(0xFFFC) as u16, maximum_length: (bytes + 2).min(0xFFFE) as u16, buffer: wide.leak().as_mut_ptr() }
}

pub fn set_params(image: &str, line: &str) {
    let params = unsafe { &mut *(*peb()).params };
    params.image = unicode(image);
    params.line = unicode(line);
}

pub fn set_base(base: usize) { unsafe { (*peb()).base = base }; }

fn text(t: *const Text) -> String {
    unsafe { String::from_utf16_lossy(std::slice::from_raw_parts((*t).buffer, (*t).length as usize / 2)) }
}

fn main() {
    set_params("C:\\game.exe", "game -x");
    set_base(0x1400);
    let p = peb();
    unsafe {
        let l = (*p).ldr;
        println!("{} {} {} {:#x} {}", (*p).major, (*p).minor, (*l).length, (*p).base, (*p).cpus > 0);
        println!("{}", (*l).one.flink == (*l).one.blink && (*l).one.flink != (*l).two.flink);
        println!("{}", (*l).two.flink == &raw mut (*l).two);
        let q = (*p).params;
        println!("{} {} {}", (*q).length, (*q).flags, *(*q).environment);
        println!("{} | {}", text(&raw const (*q).image), text(&raw const (*q).line));
    }
}
