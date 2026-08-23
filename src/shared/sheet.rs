use serde::{Deserialize, Serialize};

use super::process::Process;

/// Sheet (The Workspace / Namespace)
/// Role: It contains related processes, shared environment variables, and global configurations.
/// It answers the question: "What domain or project does this workload belong to?"

#[derive(Clone, Serialize, Deserialize)]
pub struct Sheet {
    pub name: String,
    pub jobs: Vec<Process>,
}

impl Sheet {
    pub fn new(name: String, jobs: Vec<Process>) -> Self {
        Sheet { name, jobs }
    }
}
