use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::shared::tasks::task::{Execute, Task};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DelayTask {
    pub delay: u64,
}

impl DelayTask {
    pub fn new(delay: u64) -> Self {
        DelayTask { delay }
    }
    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }
}

impl Execute for DelayTask {
    fn run(&self) {
        std::thread::sleep(Duration::from_secs(self.delay));
    }
}

impl From<DelayTask> for Task {
    fn from(task: DelayTask) -> Self {
        Task::Delay(task)
    }
}
