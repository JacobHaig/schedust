use std::collections::HashMap;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::process::Status::NotStarted;

use super::job::Job;

/// process (The Pipeline / Workflow)
/// Mental Model: A directed graph or a sequenced schedule (e.g., cron-based or event-driven).
/// Role: It represents a recurring or triggered workflow.
/// It manages when things run (e.g., your * * * * * * cron expression) and handles top-level coordination.
/// The Process manages the Jobs. Jobs have dependanies and the process orchistrats them.

pub type Variables = Arc<Mutex<HashMap<String, String>>>;

#[derive(Clone, Serialize, Deserialize)]
pub struct Process {
    id: uuid::Uuid,
    pub name: String,
    pub status: Status,

    // The timing is in CRON format
    pub timing_cron: String,
    pub variables: Variables,

    pub jobs: Vec<Job>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Status {
    NotStarted,
    Running,
    Completed(String),
    Error(String),
    // Aborted,
    // Cancelled,
    // Hold,
    // Scheduled,
}

// implementation for Task
impl Process {
    // pub fn new(name: &str, timing: &str, job: Arc<Mutex<Job>>) -> Process {
    pub fn new(name: &str, timing: &str, jobs: Vec<Job>) -> Process {
        Process {
            id: Uuid::nil(), // empty UUID. This gets set by the scheduler
            name: name.into(),
            status: NotStarted,

            // Second, Minute, Hour, Day of Month, Month, Day of Week
            timing_cron: timing.into(),
            variables: Arc::new(Mutex::new(HashMap::new())),

            jobs,
        }
    }

    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }

    // Run the process to tigger the `job flow`.
    pub fn run(&mut self) {
        loop {
            // 1. Check if all jobs are done
            if self
                .jobs
                .iter()
                .all(|j| matches!(j.status, Status::Completed(_)))
            {
                break;
            }

            // 2. Iterate through every uncompleted job
            // Pass 1: Identify ready jobs (Immutable borrow)
            let mut ready_job_indices = Vec::new();

            for (index, job) in self.jobs.iter().enumerate() {
                if job.status == Status::NotStarted {
                    // Check if all parent dependencies are completed
                    let parents_done = job.depends_on.iter().all(|parent_id| {
                        self.jobs
                            .iter()
                            .find(|j| j.name == *parent_id)
                            .map_or(false, |p| matches!(p.status, Status::Completed(_)))
                    });

                    if parents_done {
                        ready_job_indices.push(index);
                    }
                }
            }

            // Pass 2: Trigger execution (Mutable borrow)
            for index in ready_job_indices {
                let job = &mut self.jobs[index];
                job.status = Status::Running;

                // Spawn this job on its agent asynchronously...
                // spawn_job_async(job);
            }

            std::thread::sleep(Duration::from_millis(500));
        }
    }

    /// Set the task's id.
    pub fn _set_id(&mut self, id: Uuid) {
        self.id = id;
    }

    /// Get the task's id.
    #[must_use]
    pub fn _get_id(&self) -> Uuid {
        self.id
    }
}
