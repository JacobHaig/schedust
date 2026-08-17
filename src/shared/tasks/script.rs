use serde::{Deserialize, Serialize};
use std::{default, process::Command, sync::Arc};

use crate::shared::task::Task;

#[derive(Clone, Debug, Serialize, Deserialize, Default)]

pub struct ScriptTask {
    command: String,
    env: String,

    description: Option<String>,
}

impl ScriptTask {
    pub fn new(command: String, env: String) -> Self {
        ScriptTask {
            command,
            env,
            ..default::Default::default()
        }
    }
    pub fn to_ref(self) -> Arc<Self> {
        Arc::new(self)
    }
}

#[typetag::serde]
impl Task for ScriptTask {
    fn run(&self) {
        let result = Command::new(&self.command)
            // .arg("-c")
            // .arg(&self.command)
            .current_dir(&self.env)
            .output();

        match result {
            Ok(output) => {
                println!("Output: {}", String::from_utf8_lossy(&output.stdout));
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }
}
