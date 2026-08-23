use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::shared::{process::Status, tasks::task::Task};

use super::tasks::task::Execute;

/// Job (The Stage / Unit of Work)
/// Mental Model: A collection of tasks that share a common execution context (like running on a specific target agent).
/// Role: It acts as a boundary for where and how things run.
/// For example, a Job says: "A task inside this block will dispatched together to the 'local' agent or a specific remote Linux worker."

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: uuid::Uuid,
    pub name: String,
    pub description: String,
    pub status: Status,

    pub depends_on: Vec<String>,

    pub agent: String,
    pub task: Task,
}

impl Job {
    pub fn new(
        name: &str,
        description: &str,
        agent: &str,
        task: Task,
        depends_on: Vec<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4(),
            name: name.into(),
            description: description.into(),
            agent: agent.into(),
            status: Status::NotStarted,
            depends_on,
            task,
        }
    }

    pub fn to_ref(self) -> Arc<Mutex<Self>> {
        Arc::new(Mutex::new(self))
    }

    // Runs the job
    // Have this be the starting point to send the job to the agent
    // so that the agent can run the job
    pub fn run(&self) {
        self.task.run();
    }
}
