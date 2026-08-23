use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::tasks::task::{Execute, Task};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EmailTask {
    pub to: Vec<String>,
    pub from: String,
    pub subject: String,
    pub body: String,
}

impl EmailTask {
    pub fn new(to: Vec<&str>, from: &str, subject: &str, body: &str) -> EmailTask {
        EmailTask {
            to: to.into_iter().map(String::from).collect(),
            from: from.into(),
            subject: subject.into(),
            body: body.into(),
        }
    }
    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }
}

impl Execute for EmailTask {
    fn run(&self) {
        println!("[MOCK] Sending email to {:?}", self.to);
    }
}

impl From<EmailTask> for Task {
    fn from(task: EmailTask) -> Self {
        Task::Email(task)
    }
}
