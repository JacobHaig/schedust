// use std::sync::{Arc, Mutex};

// use serde::{Deserialize, Serialize};

// use crate::shared::task::Task;

// #[derive(Clone, Debug)]
// pub struct ParallelTask {
//     pub tasks: Vec<&dyn Task>,
// }

// impl ParallelTask {
//     pub fn new(tasks: Vec<&dyn Task>) -> Self {
//         Self { tasks }
//     }
// }

// impl Task for ParallelTask {
//     fn run(&self) {
//         // ParallelTask spins up its own threads
//         // and dispatches tasks to them
//         let mut handles = vec![];

//         for task in &self.tasks {
//             let task_c = task.clone();
//             // let variables_c = variables.clone();

//             let handle = std::thread::spawn(move || {
//                 let task_locked = task_c.lock().unwrap();

//                 task_locked.run_task();
//             });
//             handles.push(handle);
//         }

//         for handle in handles {
//             handle.join().unwrap();
//         }
//     }
// }
