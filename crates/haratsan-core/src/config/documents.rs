#[derive(Debug, Clone)]
pub struct DocumentsConfig {
    pub pdftotext: Option<String>,
    pub pdftoppm: Option<String>,
    pub tesseract: Option<String>,
    pub soffice: Option<String>,
    pub pandoc: Option<String>,
    pub ocr_lang: String,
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
            ocr_lang: "eng+rus".into(),
            cache: true,
        }
    }
}
