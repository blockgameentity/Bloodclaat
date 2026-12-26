//! The reader of folders and of links of the crate of this name, in short.
#![allow(non_camel_case_types)]

pub mod general {
    #[repr(C)]
    #[derive(Default)]
    pub struct IncompleteArray<T>(std::marker::PhantomData<T>, [T; 0]);

    #[repr(C)]
    pub struct linux_dirent64 {
        pub d_ino: u64,
        pub d_off: i64,
        pub d_reclen: u16,
        pub d_type: u8,
        pub d_name: IncompleteArray<i8>,
    }
}

pub mod utils {
    pub(crate) const fn as_ptr<T>(t: &T) -> *const T {
        t
    }
}

pub mod backend {
    pub mod io {
        pub mod errno {
            #[derive(Clone, Copy, PartialEq, Eq, Debug)]
            pub struct Errno(pub(crate) u16);

            impl Errno {
                pub fn raw_os_error(self) -> i32 {
                    (self.0 as i16 as i32).wrapping_neg()
                }
            }
        }
    }

    pub mod fs {
        pub mod syscalls {
            use crate::backend::io::errno::Errno;
            use std::ffi::CStr;
            use std::os::fd::{AsRawFd, BorrowedFd};

            unsafe extern "C" {
                fn getdents64(fd: i32, to: *mut u8, len: usize) -> isize;
                #[link_name = "readlinkat"]
                fn c_readlinkat(fd: i32, path: *const i8, to: *mut u8, len: usize) -> isize;
            }

            fn ret(got: isize) -> Result<usize, Errno> {
                if got < 0 {
                    let code = std::io::Error::last_os_error().raw_os_error().unwrap();
                    return Err(Errno(code.wrapping_neg() as u16));
                }
                Ok(got as usize)
            }

            pub(crate) fn getdents(fd: BorrowedFd<'_>, dirent: &mut [u8]) -> Result<usize, Errno> {
                unsafe { ret(getdents64(fd.as_raw_fd(), dirent.as_mut_ptr(), dirent.len())) }
            }

            pub(crate) unsafe fn readlinkat(
                fd: BorrowedFd<'_>,
                path: &CStr,
                buf: (*mut u8, usize),
            ) -> Result<usize, Errno> {
                unsafe { ret(c_readlinkat(fd.as_raw_fd(), path.as_ptr(), buf.0, buf.1)) }
            }
        }

        pub mod dir {
            use crate::backend::io::errno::Errno;
            use crate::general::linux_dirent64;
            use crate::utils::as_ptr;
            use std::ffi::{CStr, CString};
            use std::os::fd::{AsFd, OwnedFd};

            pub struct Dir {
                fd: OwnedFd,
                any_errors: bool,
                buf: Vec<u8>,
                pos: usize,
            }

            pub struct DirEntry {
                pub d_ino: u64,
                pub d_type: u8,
                pub name: CString,
            }

            fn retry_on_intr<T, F: FnMut() -> Result<T, Errno>>(mut f: F) -> Result<T, Errno> {
                loop {
                    match f() {
                        Err(Errno(0xfffc)) => (),
                        result => return result,
                    }
                }
            }

            impl Dir {
                pub fn new<Fd: Into<OwnedFd>>(fd: Fd) -> Result<Self, Errno> {
                    Ok(Self { fd: fd.into(), any_errors: false, buf: Vec::new(), pos: 0 })
                }

                pub fn read(&mut self) -> Option<Result<DirEntry, Errno>> {
                    if self.any_errors {
                        return None;
                    }
                    let z = linux_dirent64 { d_ino: 0, d_off: 0, d_type: 0, d_reclen: 0, d_name: Default::default() };
                    let base = as_ptr(&z) as usize;
                    let offsetof_d_reclen = (as_ptr(&z.d_reclen) as usize) - base;
                    let offsetof_d_name = (as_ptr(&z.d_name) as usize) - base;
                    let offsetof_d_ino = (as_ptr(&z.d_ino) as usize) - base;
                    let offsetof_d_type = (as_ptr(&z.d_type) as usize) - base;
                    if self.buf.len() - self.pos < size_of::<linux_dirent64>() {
                        match self.read_more()? {
                            Ok(()) => (),
                            Err(err) => return Some(Err(err)),
                        }
                    }
                    let pos = self.pos;
                    let d_reclen = u16::from_ne_bytes([
                        self.buf[pos + offsetof_d_reclen],
                        self.buf[pos + offsetof_d_reclen + 1],
                    ]);
                    self.pos += d_reclen as usize;
                    let name_start = pos + offsetof_d_name;
                    let name_len = self.buf[name_start..].iter().position(|x| *x == b'\0').unwrap();
                    let name = CStr::from_bytes_with_nul(&self.buf[name_start..][..=name_len]).unwrap();
                    let name = name.to_owned();
                    let mut ino = [0; 8];
                    ino.copy_from_slice(&self.buf[pos + offsetof_d_ino..][..8]);
                    let d_type = self.buf[pos + offsetof_d_type];
                    Some(Ok(DirEntry { d_ino: u64::from_ne_bytes(ino), d_type, name }))
                }

                fn read_more(&mut self) -> Option<Result<(), Errno>> {
                    if self.buf.len() < 1024 * size_of::<linux_dirent64>() {
                        self.buf.reserve(32 * size_of::<linux_dirent64>());
                    }
                    self.buf.resize(self.buf.capacity(), 0);
                    let nread = match retry_on_intr(|| {
                        crate::backend::fs::syscalls::getdents(self.fd.as_fd(), &mut self.buf)
                    }) {
                        Ok(nread) => nread,
                        Err(Errno(0xfffe)) => {
                            self.any_errors = true;
                            return None;
                        }
                        Err(err) => {
                            self.any_errors = true;
                            return Some(Err(err));
                        }
                    };
                    self.buf.resize(nread, 0);
                    self.pos = 0;
                    if nread == 0 { None } else { Some(Ok(())) }
                }
            }

            impl Iterator for Dir {
                type Item = Result<DirEntry, Errno>;
                fn next(&mut self) -> Option<Self::Item> {
                    Dir::read(self)
                }
            }
        }
    }
}

pub mod fs {
    pub use crate::backend::fs::dir::{Dir, DirEntry};
    pub use at::readlinkat;

    pub mod at {
        use crate::backend::io::errno::Errno;
        use std::ffi::{CStr, CString};
        use std::os::fd::{AsFd, BorrowedFd};

        pub fn readlinkat<Fd: AsFd, B: Into<Vec<u8>>>(dirfd: Fd, path: &CStr, reuse: B) -> Result<CString, Errno> {
            _readlinkat(dirfd.as_fd(), path, reuse.into())
        }

        fn _readlinkat(dirfd: BorrowedFd<'_>, path: &CStr, mut buffer: Vec<u8>) -> Result<CString, Errno> {
            buffer.clear();
            buffer.reserve(256);
            loop {
                let buf = buffer.spare_capacity_mut();
                let nread = unsafe {
                    crate::backend::fs::syscalls::readlinkat(dirfd.as_fd(), path, (buf.as_mut_ptr().cast(), buf.len()))?
                };
                if nread < buffer.capacity() {
                    unsafe {
                        buffer.set_len(nread);
                        return Ok(CString::from_vec_unchecked(buffer));
                    }
                }
                buffer.reserve(buffer.capacity() + 1);
            }
        }
    }
}
