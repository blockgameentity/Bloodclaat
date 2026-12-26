//! An error of a crate that still derives with thiserror 1.

#[derive(Debug, thiserror::Error)]
#[error("no stock of {0}")]
pub struct Stock(pub String);

#[derive(Debug, thiserror::Error)]
pub enum Order {
    #[error("order {0} not filled")]
    Unfilled(u32, #[source] Stock),
}
