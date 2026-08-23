use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::tasks::task::{Execute, Task};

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

impl Execute for PrintTask {
    fn run(&self) {
        println!("{}", self.message);
    }
}

impl From<PrintTask> for Task {
    fn from(task: PrintTask) -> Self {
        Task::Print(task)
    }
}
