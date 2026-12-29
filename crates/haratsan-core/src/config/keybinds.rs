use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(transparent)]
pub struct KeybindsConfig(pub BTreeMap<String, String>);

impl KeybindsConfig {
    pub fn get(&self, key: &str) -> Option<&String> {
        self.0.get(key)
    }
}
