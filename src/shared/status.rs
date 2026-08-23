use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
