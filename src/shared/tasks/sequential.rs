// use std::sync::{Arc, Mutex};

// use serde::{Deserialize, Serialize};

// use crate::shared::task::Task;

// #[derive(Clone, Deserialize, Serialize)]
// pub struct SequentialTask {
//     pub tasks: Vec<Arc<dyn Task>>,
// }

// impl SequentialTask {
//     pub fn new(tasks: Vec<Arc<dyn Task>>) -> Self {
//         Self { tasks }
//     }
// }

// impl Task for SequentialTask {
//     fn run(&self) {
//         for task in &self.tasks {
//             task.run();
//         }
//     }
// }
