//! A stand-in for `futures`, at the paths the real crate has: a future that never waits for
//! anything outside itself.
pub mod executor {
    pub fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
        let mut context = std::task::Context::from_waker(std::task::Waker::noop());
        let mut future = std::pin::pin!(future);
        loop {
            if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
                return value;
            }
        }
    }
}
