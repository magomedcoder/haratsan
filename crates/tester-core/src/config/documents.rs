use super::defaults::default_true;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DocumentsConfig {
    #[serde(default)]
    pub pdftotext: Option<String>,
    #[serde(default)]
    pub pdftoppm: Option<String>,
    #[serde(default)]
    pub tesseract: Option<String>,
    #[serde(default)]
    pub soffice: Option<String>,
    #[serde(default)]
    pub pandoc: Option<String>,
    #[serde(default = "default_ocr_lang")]
    pub ocr_lang: String,
    #[serde(default = "default_true")]
    pub cache: bool,
}

impl Default for DocumentsConfig {
    fn default() -> Self {
        Self {
            pdftotext: None,
            pdftoppm: None,
            tesseract: None,
            soffice: None,
            pandoc: None,
            ocr_lang: default_ocr_lang(),
            cache: true,
        }
    }
}

fn default_ocr_lang() -> String {
    "eng+rus".into()
}
