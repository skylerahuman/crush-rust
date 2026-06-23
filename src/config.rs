use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use anyhow::{Result, Context};
use std::fs;

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Config {
    #[serde(rename = "$schema", skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default)]
    pub models: HashMap<SelectedModelType, SelectedModel>,
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,
    #[serde(default)]
    pub mcp: HashMap<String, MCPConfig>,
    #[serde(default)]
    pub lsp: HashMap<String, LSPConfig>,
    #[serde(default)]
    pub options: Option<Options>,
    #[serde(default)]
    pub permissions: Option<Permissions>,
    #[serde(default)]
    pub tools: Tools,
    #[serde(default)]
    pub hooks: HashMap<String, Vec<HookConfig>>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum SelectedModelType {
    Large,
    Small,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct SelectedModel {
    pub model: String,
    pub provider: String,
    pub reasoning_effort: Option<String>,
    pub think: Option<bool>,
    pub max_tokens: Option<i64>,
    pub temperature: Option<f64>,
    pub top_p: Option<f64>,
    pub top_k: Option<i64>,
    pub frequency_penalty: Option<f64>,
    pub presence_penalty: Option<f64>,
    #[serde(default)]
    pub provider_options: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ProviderConfig {
    pub id: Option<String>,
    pub name: Option<String>,
    pub base_url: Option<String>,
    #[serde(rename = "type")]
    pub provider_type: Option<String>,
    pub api_key: Option<String>,
    pub disable: Option<bool>,
    pub system_prompt_prefix: Option<String>,
    #[serde(default)]
    pub extra_headers: HashMap<String, String>,
    #[serde(default)]
    pub extra_body: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub provider_options: HashMap<String, serde_json::Value>,
    pub flat_rate: Option<bool>,
    pub discover_models: Option<bool>,
    #[serde(default)]
    pub models: Vec<Model>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub cost_per_1m_in: Option<f64>,
    pub cost_per_1m_out: Option<f64>,
    pub cost_per_1m_in_cached: Option<f64>,
    pub cost_per_1m_out_cached: Option<f64>,
    pub context_window: Option<i64>,
    pub default_max_tokens: Option<i64>,
    pub can_reason: Option<bool>,
    pub reasoning_levels: Option<Vec<String>>,
    pub default_reasoning_effort: Option<String>,
    pub supports_images: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct MCPConfig {
    pub command: Option<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(rename = "type")]
    pub mcp_type: String,
    pub url: Option<String>,
    pub disabled: Option<bool>,
    pub disabled_tools: Option<Vec<String>>,
    pub enabled_tools: Option<Vec<String>>,
    pub timeout: Option<i32>,
    #[serde(default)]
    pub headers: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct LSPConfig {
    pub disabled: Option<bool>,
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: HashMap<String, String>,
    pub filetypes: Option<Vec<String>>,
    pub root_markers: Option<Vec<String>>,
    #[serde(default)]
    pub init_options: HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub options: HashMap<String, serde_json::Value>,
    pub timeout: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Options {
    #[serde(default)]
    pub context_paths: Vec<String>,
    #[serde(default)]
    pub global_context_paths: Vec<String>,
    #[serde(default)]
    pub skills_paths: Vec<String>,
    pub tui: Option<TUIOptions>,
    pub debug: Option<bool>,
    pub debug_lsp: Option<bool>,
    pub disable_auto_summarize: Option<bool>,
    pub data_directory: Option<String>,
    #[serde(default)]
    pub disabled_tools: Vec<String>,
    pub disable_provider_auto_update: Option<bool>,
    pub disable_default_providers: Option<bool>,
    pub attribution: Option<Attribution>,
    pub disable_metrics: Option<bool>,
    pub initialize_as: Option<String>,
    pub auto_lsp: Option<bool>,
    pub progress: Option<bool>,
    pub notification_style: Option<String>,
    #[serde(default)]
    pub disabled_skills: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct TUIOptions {
    pub compact_mode: Option<bool>,
    pub diff_mode: Option<String>,
    pub completions: Option<Completions>,
    pub transparent: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Completions {
    pub max_depth: Option<i32>,
    pub max_items: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Attribution {
    pub trailer_style: Option<String>,
    pub generated_with: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Permissions {
    #[serde(default)]
    pub allowed_tools: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct Tools {
    #[serde(default)]
    pub ls: ToolLs,
    #[serde(default)]
    pub grep: ToolGrep,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ToolLs {
    pub max_depth: Option<i32>,
    pub max_items: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct ToolGrep {
    pub timeout: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct HookConfig {
    pub name: Option<String>,
    pub matcher: Option<String>,
    pub command: String,
    pub timeout: Option<i32>,
}

impl Config {
    pub fn load(working_dir: PathBuf, _data_dir: Option<String>, _debug: bool) -> Result<Self> {
        let config_path = working_dir.join("crush.json");
        if config_path.exists() {
            let content = fs::read_to_string(&config_path)?;
            let config: Config = serde_json::from_str(&content)
                .context(format!("Failed to parse config at {:?}", config_path))?;
            Ok(config)
        } else {
            Ok(Config::default())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert!(config.models.is_empty());
    }
}
