use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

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
}

impl Task for PrintTask {
    fn run(&self) {
        println!("{}", self.message);
    }
}
