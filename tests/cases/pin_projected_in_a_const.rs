// What `pin_project_lite` writes stands in a `const _` of each type, by the same names in every one: a projection by
// `&mut`, one by `&`, and a type around another that lends what is inside it, as futures' `delegate_all!` makes them.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Countdown(u32);

impl Future for Countdown {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<u32> {
        if self.0 == 0 {
            return Poll::Ready(7);
        }
        self.0 -= 1;
        Poll::Pending
    }
}

pub struct Held<F: Future> {
    inner: F,
    last: Option<F::Output>,
    polls: u32,
}

const _: () = {
    pub struct Projection<'__pin, F: Future>
    where
        Held<F>: '__pin,
    {
        inner: Pin<&'__pin mut F>,
        last: &'__pin mut Option<F::Output>,
        polls: &'__pin mut u32,
    }
    #[allow(dead_code)]
    pub struct ProjectionRef<'__pin, F: Future>
    where
        Held<F>: '__pin,
    {
        inner: Pin<&'__pin F>,
        last: &'__pin Option<F::Output>,
        polls: &'__pin u32,
    }
    #[allow(dead_code)]
    impl<F: Future> Held<F> {
        #[doc(hidden)]
        #[inline]
        fn project<'__pin>(self: Pin<&'__pin mut Self>) -> Projection<'__pin, F> {
            unsafe {
                let Self { inner, last, polls } = self.get_unchecked_mut();
                Projection { inner: Pin::new_unchecked(inner), last: last, polls: polls }
            }
        }
        #[doc(hidden)]
        #[inline]
        fn project_ref<'__pin>(self: Pin<&'__pin Self>) -> ProjectionRef<'__pin, F> {
            unsafe {
                let Self { inner, last, polls } = self.get_ref();
                ProjectionRef { inner: Pin::new_unchecked(inner), last: last, polls: polls }
            }
        }
    }
};

impl<F: Future> Held<F> {
    fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut F> {
        self.project().inner
    }
    fn asked(self: Pin<&Self>) -> u32 {
        *self.project_ref().polls
    }
}

impl<F: Future> Future for Held<F> {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        let this = self.project();
        *this.polls += 1;
        match this.inner.poll(cx) {
            Poll::Ready(v) => {
                *this.last = Some(v);
                Poll::Ready(*this.polls)
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

pub struct Around<F: Future> {
    inner: Held<F>,
}

const _: () = {
    pub struct Projection<'__pin, F: Future>
    where
        Around<F>: '__pin,
    {
        inner: Pin<&'__pin mut Held<F>>,
    }
    #[allow(dead_code)]
    pub struct ProjectionRef<'__pin, F: Future>
    where
        Around<F>: '__pin,
    {
        inner: Pin<&'__pin Held<F>>,
    }
    #[allow(dead_code)]
    impl<F: Future> Around<F> {
        #[doc(hidden)]
        #[inline]
        fn project<'__pin>(self: Pin<&'__pin mut Self>) -> Projection<'__pin, F> {
            unsafe {
                let Self { inner } = self.get_unchecked_mut();
                Projection { inner: Pin::new_unchecked(inner) }
            }
        }
        #[doc(hidden)]
        #[inline]
        fn project_ref<'__pin>(self: Pin<&'__pin Self>) -> ProjectionRef<'__pin, F> {
            unsafe {
                let Self { inner } = self.get_ref();
                ProjectionRef { inner: Pin::new_unchecked(inner) }
            }
        }
    }
};

impl<F: Future> Around<F> {
    pub fn get_pin_mut(self: Pin<&mut Self>) -> Pin<&mut F> {
        self.project().inner.get_pin_mut()
    }
}

impl<F: Future> Future for Around<F> {
    type Output = <Held<F> as Future>::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.project().inner.poll(cx)
    }
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    let mut a = Around { inner: Held { inner: Countdown(2), last: None, polls: 0 } };
    println!("{:?}", Pin::new(&mut a).poll(&mut cx));
    println!("{:?}", Pin::new(&mut a).get_pin_mut().poll(&mut cx));
    println!("{:?}", Pin::new(&mut a).poll(&mut cx));
    println!("{} {:?}", Pin::new(&a.inner).asked(), a.inner.last);
}
