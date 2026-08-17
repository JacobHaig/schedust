use std::sync::Arc;

#[typetag::serde(tag = "type")]
pub trait Task: Send + Sync {
    fn run(&self);
}
