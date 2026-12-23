//! The parts of crossbeam_channel the case calls, under the paths the real crate has, over
//! `std::sync::mpsc`. The translator does not read it: crossbeam_channel is a mapped crate.
mod channel {
    use crate::err::*;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::sync::{Arc, Mutex, mpsc};
    use std::time::Duration;

    enum Way<T> {
        Free(mpsc::Sender<T>),
        Held(mpsc::SyncSender<T>),
    }

    pub struct Sender<T> {
        way: Way<T>,
        len: Arc<AtomicUsize>,
        bound: Option<usize>,
    }

    pub struct Receiver<T> {
        from: Arc<Mutex<mpsc::Receiver<T>>>,
        len: Arc<AtomicUsize>,
        bound: Option<usize>,
    }

    fn pair<T>(way: Way<T>, from: mpsc::Receiver<T>, bound: Option<usize>) -> (Sender<T>, Receiver<T>) {
        let len = Arc::new(AtomicUsize::new(0));
        (Sender { way, len: len.clone(), bound }, Receiver { from: Arc::new(Mutex::new(from)), len, bound })
    }

    pub fn unbounded<T>() -> (Sender<T>, Receiver<T>) {
        let (tx, rx) = mpsc::channel();
        pair(Way::Free(tx), rx, None)
    }

    pub fn bounded<T>(cap: usize) -> (Sender<T>, Receiver<T>) {
        let (tx, rx) = mpsc::sync_channel(cap);
        pair(Way::Held(tx), rx, Some(cap))
    }

    impl<T> Sender<T> {
        pub fn send(&self, t: T) -> Result<(), SendError<T>> {
            match &self.way {
                Way::Free(s) => s.send(t).map_err(|e| SendError(e.0))?,
                Way::Held(s) => s.send(t).map_err(|e| SendError(e.0))?,
            }
            self.len.fetch_add(1, SeqCst);
            Ok(())
        }
        pub fn try_send(&self, t: T) -> Result<(), TrySendError<T>> {
            match &self.way {
                Way::Free(s) => s.send(t).map_err(|e| TrySendError::Disconnected(e.0))?,
                Way::Held(s) => s.try_send(t).map_err(|e| match e {
                    mpsc::TrySendError::Full(t) => TrySendError::Full(t),
                    mpsc::TrySendError::Disconnected(t) => TrySendError::Disconnected(t),
                })?,
            }
            self.len.fetch_add(1, SeqCst);
            Ok(())
        }
        pub fn len(&self) -> usize {
            self.len.load(SeqCst)
        }
        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }
        pub fn is_full(&self) -> bool {
            self.bound.is_some_and(|b| self.len() >= b)
        }
    }

    impl<T> Clone for Sender<T> {
        fn clone(&self) -> Self {
            let way = match &self.way {
                Way::Free(s) => Way::Free(s.clone()),
                Way::Held(s) => Way::Held(s.clone()),
            };
            Sender { way, len: self.len.clone(), bound: self.bound }
        }
    }

    impl<T> Clone for Receiver<T> {
        fn clone(&self) -> Self {
            Receiver { from: self.from.clone(), len: self.len.clone(), bound: self.bound }
        }
    }

    impl<T> Receiver<T> {
        fn took(&self, t: T) -> T {
            self.len.fetch_sub(1, SeqCst);
            t
        }
        pub fn recv(&self) -> Result<T, RecvError> {
            let got = self.from.lock().unwrap().recv();
            got.map(|t| self.took(t)).map_err(|_| RecvError)
        }
        pub fn try_recv(&self) -> Result<T, TryRecvError> {
            let got = self.from.lock().unwrap().try_recv();
            got.map(|t| self.took(t)).map_err(|e| match e {
                mpsc::TryRecvError::Empty => TryRecvError::Empty,
                mpsc::TryRecvError::Disconnected => TryRecvError::Disconnected,
            })
        }
        pub fn recv_timeout(&self, d: Duration) -> Result<T, RecvTimeoutError> {
            let got = self.from.lock().unwrap().recv_timeout(d);
            got.map(|t| self.took(t)).map_err(|e| match e {
                mpsc::RecvTimeoutError::Timeout => RecvTimeoutError::Timeout,
                mpsc::RecvTimeoutError::Disconnected => RecvTimeoutError::Disconnected,
            })
        }
        pub fn iter(&self) -> impl Iterator<Item = T> + '_ {
            std::iter::from_fn(|| self.recv().ok())
        }
        pub fn len(&self) -> usize {
            self.len.load(SeqCst)
        }
        pub fn is_empty(&self) -> bool {
            self.len() == 0
        }
        pub fn is_full(&self) -> bool {
            self.bound.is_some_and(|b| self.len() >= b)
        }
    }
}

mod err {
    use std::fmt;

    pub struct SendError<T>(pub T);
    pub enum TrySendError<T> {
        Full(T),
        Disconnected(T),
    }
    #[derive(Debug)]
    pub struct RecvError;
    #[derive(Debug, PartialEq)]
    pub enum TryRecvError {
        Empty,
        Disconnected,
    }
    #[derive(Debug, PartialEq)]
    pub enum RecvTimeoutError {
        Timeout,
        Disconnected,
    }

    impl<T> fmt::Debug for SendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            "SendError(..)".fmt(f)?;
            Ok(())
        }
    }
    impl<T> fmt::Display for SendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            "sending on a disconnected channel".fmt(f)
        }
    }
    impl<T> fmt::Debug for TrySendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match *self {
                TrySendError::Full(..) => "Full(..)".fmt(f),
                TrySendError::Disconnected(..) => "Disconnected(..)".fmt(f),
            }
        }
    }
    impl<T> fmt::Display for TrySendError<T> {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match *self {
                TrySendError::Full(..) => "sending into a full channel".fmt(f),
                TrySendError::Disconnected(..) => "sending on a disconnected channel".fmt(f),
            }
        }
    }
    impl fmt::Display for RecvError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            "receiving on an empty and disconnected channel".fmt(f)
        }
    }
    impl fmt::Display for TryRecvError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match *self {
                TryRecvError::Empty => "receiving on an empty channel".fmt(f),
                TryRecvError::Disconnected => "receiving on an empty and disconnected channel".fmt(f),
            }
        }
    }
    impl fmt::Display for RecvTimeoutError {
        fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
            match *self {
                RecvTimeoutError::Timeout => "timed out waiting on receive operation".fmt(f),
                RecvTimeoutError::Disconnected => "channel is empty and disconnected".fmt(f),
            }
        }
    }
}

pub use channel::{Receiver, Sender, bounded, unbounded};
pub use err::{RecvError, RecvTimeoutError, SendError, TryRecvError, TrySendError};
