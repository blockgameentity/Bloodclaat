// A pinned value put in place of another as pin-project-lite writes it: the fields that are not pinned come out, the
// pinned ones end where they were, first of all. And a method that answers one field of a projection.
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::pin::Pin;

struct Overwrite<T> {
    target: *mut T,
    value: ManuallyDrop<T>,
}

impl<T> Overwrite<T> {
    unsafe fn new(target: *mut T, value: T) -> Self {
        Self { target, value: ManuallyDrop::new(value) }
    }
}

impl<T> Drop for Overwrite<T> {
    fn drop(&mut self) {
        unsafe { std::ptr::write(self.target, std::ptr::read(&*self.value)) }
    }
}

struct DropInPlace<T: ?Sized>(*mut T);

impl<T: ?Sized> DropInPlace<T> {
    unsafe fn new(ptr: *mut T) -> Self {
        Self(ptr)
    }
}

impl<T: ?Sized> Drop for DropInPlace<T> {
    fn drop(&mut self) {
        unsafe { std::ptr::drop_in_place(self.0) }
    }
}

enum State<T, R> {
    Value { value: T },
    Work { work: R, note: String },
    Empty,
}

#[allow(dead_code)]
enum StateProj<'a, T, R> {
    Value { value: &'a mut T },
    Work { work: Pin<&'a mut R>, note: &'a mut String },
    Empty,
}

#[allow(dead_code)]
enum StateReplaced<T, R> {
    Value { value: T },
    Work { work: PhantomData<R>, note: String },
    Empty,
}

impl<T, R> State<T, R> {
    fn project<'a>(self: Pin<&'a mut Self>) -> StateProj<'a, T, R> {
        unsafe {
            match self.get_unchecked_mut() {
                Self::Value { value } => StateProj::Value { value },
                Self::Work { work, note } => StateProj::Work { work: Pin::new_unchecked(work), note },
                Self::Empty => StateProj::Empty,
            }
        }
    }

    fn project_replace(self: Pin<&mut Self>, replacement: Self) -> StateReplaced<T, R> {
        unsafe {
            let this: *mut Self = self.get_unchecked_mut();
            let _guard = Overwrite::new(this, replacement);
            match &mut *this {
                Self::Value { value } => {
                    let result = StateReplaced::Value { value: std::ptr::read(value) };
                    {
                        ();
                    }
                    result
                }
                Self::Work { work, note } => {
                    let result = StateReplaced::Work { work: PhantomData, note: std::ptr::read(note) };
                    {
                        let _guard = DropInPlace::new(work);
                        ();
                    }
                    result
                }
                Self::Empty => StateReplaced::Empty,
            }
        }
    }

    fn work(self: Pin<&mut Self>) -> Option<Pin<&mut R>> {
        match self.project() {
            StateProj::Work { work, .. } => Some(work),
            _ => None,
        }
    }

    fn take_value(self: Pin<&mut Self>) -> Option<T> {
        match &*self {
            Self::Value { .. } => match self.project_replace(Self::Empty) {
                StateReplaced::Value { value } => Some(value),
                _ => unreachable!(),
            },
            _ => None,
        }
    }

    fn take_note(self: Pin<&mut Self>) -> String {
        match self.project_replace(Self::Empty) {
            StateReplaced::Work { note, .. } => {
                println!("  in the arm");
                note
            }
            StateReplaced::Value { .. } => "a value".to_string(),
            StateReplaced::Empty => "empty".to_string(),
        }
    }
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("  {} ends", self.0);
    }
}

fn main() {
    let mut state: Pin<Box<State<String, Loud>>> = Box::pin(State::Value { value: "first".to_string() });
    println!("work: {}", matches!(state.as_mut().work(), Some(_)));
    println!("{:?}", state.as_mut().take_value());
    println!("{:?}", state.as_mut().take_value());
    state.set(State::Work { work: Loud(1), note: "noted".to_string() });
    if let Some(work) = state.as_mut().work() {
        println!("work {}", work.0);
    }
    let n = match state.as_mut().work() {
        Some(work) => work.0 + 1,
        None => 0,
    };
    println!("{n}");
    println!("{:?}", state.as_mut().take_value());
    println!("{}", state.as_mut().take_note());
    println!("{}", state.as_mut().take_note());
    state.set(State::Work { work: Loud(2), note: String::new() });
    println!("end");
}
