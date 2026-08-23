use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::tasks::{delay::DelayTask, email::EmailTask, print::PrintTask};

/// Task (The Atomic Operation)
/// Mental Model: The leaf node. A single, indivisible instruction.
/// Role: The actual work (e.g., PrintTask, HttpTask, ShellScriptTask).
/// It doesn't care about cron schedules, agents, or groupings—it only knows how to execute its specific payload and return a success/failure status.

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Task {
    Print(PrintTask),
    Delay(DelayTask),
    Email(EmailTask),
}

pub trait Execute {
    fn run(&self);
}

impl Task {
    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }
}

impl Execute for Task {
    fn run(&self) {
        match self {
            Task::Print(print_task) => print_task.run(),
            Task::Delay(delay_task) => delay_task.run(),
            Task::Email(email_task) => email_task.run(),
        }
    }
}
