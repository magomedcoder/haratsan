use super::defaults::default_true;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalysisConfig {
    #[serde(default = "default_true")]
    pub index: bool,
    #[serde(default = "default_true")]
    pub graph: bool,
    #[serde(default)]
    pub embeddings: bool,
    #[serde(default)]
    pub embeddings_model: String,
    #[serde(default = "default_max_map_tokens")]
    pub max_map_tokens: u32,
    #[serde(default = "default_semantic_top_k")]
    pub semantic_top_k: u32,
    #[serde(default = "default_grep_max_hits")]
    pub grep_max_hits: u32,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            index: true,
            graph: true,
            embeddings: false,
            embeddings_model: String::new(),
            max_map_tokens: default_max_map_tokens(),
            semantic_top_k: default_semantic_top_k(),
            grep_max_hits: default_grep_max_hits(),
        }
    }
}

fn default_max_map_tokens() -> u32 {
    2000
}

fn default_semantic_top_k() -> u32 {
    8
}

fn default_grep_max_hits() -> u32 {
    50
}
