//! An `io::Error` made of a kind alone, converted each way the source can write it.
use std::io::{Error, ErrorKind};

fn refused(kind: ErrorKind) -> Result<(), Error> {
    Err(kind.into())
}

pub fn run() -> String {
    use ErrorKind::*;
    let kinds = [
        NotFound, PermissionDenied, ConnectionRefused, ConnectionReset, HostUnreachable, NetworkUnreachable,
        ConnectionAborted, NotConnected, AddrInUse, AddrNotAvailable, NetworkDown, BrokenPipe, AlreadyExists,
        WouldBlock, NotADirectory, IsADirectory, DirectoryNotEmpty, ReadOnlyFilesystem, StaleNetworkFileHandle,
        InvalidInput, InvalidData, TimedOut, WriteZero, StorageFull, NotSeekable, QuotaExceeded, FileTooLarge,
        ResourceBusy, ExecutableFileBusy, Deadlock, CrossesDevices, TooManyLinks, ArgumentListTooLong,
        Interrupted, Unsupported, UnexpectedEof, OutOfMemory, Other,
    ];
    let mut out = String::new();
    for kind in kinds {
        let e = Error::from(kind);
        out.push_str(&format!("{e} | {e:?} | {:?} {:?}\n", e.kind(), e.raw_os_error()));
    }
    if let Err(e) = refused(InvalidFilename) {
        out.push_str(&format!("{e} | {e:?}"));
    }
    out
}
