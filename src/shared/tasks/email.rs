use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::shared::task::Task;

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

#[typetag::serde]
impl Task for EmailTask {
    fn run(&self) {
        println!("[MOCK] Sending email to {:?}", self.to);
    }
}
