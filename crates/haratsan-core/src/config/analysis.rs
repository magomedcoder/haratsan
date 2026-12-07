use super::defaults::default_true;

#[derive(Debug, Clone)]
pub struct AnalysisConfig {
    pub index: bool,
    pub graph: bool,
    pub embeddings: bool,
    pub embeddings_model: String,
    pub max_map_tokens: u32,
    pub semantic_top_k: u32,
    pub grep_max_hits: u32,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            index: default_true(),
            graph: default_true(),
            embeddings: false,
            embeddings_model: String::new(),
            max_map_tokens: 2000,
            semantic_top_k: 8,
            grep_max_hits: 50,
        }
    }
}
