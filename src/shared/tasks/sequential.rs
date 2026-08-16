use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};

use crate::shared::{task::Task, tasks::print::PrintTask};

#[derive(Clone, Debug, Serialize)]
pub struct SequentialTask {
    pub tasks: Vec<&dyn Task>,
}

impl SequentialTask {
    pub fn new(tasks: Vec<&dyn Task>) -> Self {
        Self { tasks }
    }
}

impl Task for SequentialTask {
    fn run(&self) {
        for task in &self.tasks {
            let task_c = task.clone();
            // let variables_c = variables.clone();

            let task_locked = task_c.lock().unwrap();

            task_locked.run_task();
        }
    }
}
