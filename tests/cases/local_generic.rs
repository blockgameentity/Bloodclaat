//! A generic struct declared in a method, with a generic method: declared, but a conversion its
//! method makes of the parameter is not translated.
//@ gap: Seen_take.visit: conversion
use std::marker::PhantomData;

pub trait Visit {
    fn visit(&self, x: u32) -> u32;
}

pub trait Take {
    fn take(x: u32) -> u32;
}

impl<A: Default + Into<u32>> Take for Vec<A> {
    fn take(x: u32) -> u32 {
        struct Seen<A> {
            marker: PhantomData<A>,
        }
        impl<A: Default + Into<u32>> Visit for Seen<A> {
            fn visit(&self, x: u32) -> u32 {
                A::default().into() + x
            }
        }
        Seen::<A> { marker: PhantomData }.visit(x)
    }
}

pub fn run() -> String {
    format!("{}", <Vec<u8>>::take(10))
}
