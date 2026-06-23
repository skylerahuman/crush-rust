use anyhow::Result;
use async_trait::async_trait;
use crate::models::Message;

pub mod templates;
pub mod tools;

#[async_trait]
pub trait Agent {
    async fn run(&self, session_id: &str, prompt: &str) -> Result<Vec<Message>>;
}

pub struct Coordinator {
}

impl Coordinator {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn run(&self, _session_id: &str, _prompt: &str) -> Result<Vec<Message>> {
        Ok(vec![])
    }
}
