use anyhow::Result;
pub struct LspManager {}
impl LspManager {
    pub fn new() -> Self { Self {} }
    pub async fn start_client(&self, _name: &str) -> Result<()> { Ok(()) }
}
