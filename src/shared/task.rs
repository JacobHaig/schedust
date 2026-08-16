use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::shared::tasks::{
    delay::DelayTask, email::EmailTask, parrallel::ParallelTask, print::PrintTask,
    script::ScriptTask, sequential::SequentialTask,
};

// #[derive(Clone, Debug, Serialize, Deserialize)]
// #[serde(untagged)]
// #[serde(tag = "type")]

pub trait Task {
    fn run(&self);
}
