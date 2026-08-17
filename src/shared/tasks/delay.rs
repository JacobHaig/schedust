use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::shared::task::Task;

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

#[typetag::serde]
impl Task for DelayTask {
    fn run(&self) {
        std::thread::sleep(Duration::from_secs(self.delay));
    }
}
