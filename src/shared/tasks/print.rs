use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::task::Task;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PrintTask {
    pub message: String,
}

impl PrintTask {
    pub fn new(message: &str) -> Self {
        PrintTask {
            message: message.into(),
        }
    }
    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }
}

#[typetag::serde]
impl Task for PrintTask {
    fn run(&self) {
        println!("{}", self.message);
    }
}
