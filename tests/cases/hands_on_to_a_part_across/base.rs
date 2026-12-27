// The traits of `hands_on_to_a_part_of_its_parameter` in a crate of their own.
pub trait Fut {
    type Ok;
    fn run(&self) -> Self::Ok;
}

pub trait Fused {
    fn is_terminated(&self) -> bool;
}
