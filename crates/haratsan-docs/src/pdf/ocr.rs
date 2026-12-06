use super::tables::PageContent;
use anyhow::{Result, bail};

pub(super) trait PageOcr {
    fn recognize_layout(&mut self, page: usize) -> Result<PageContent>;
}

pub(super) struct LocalOcr<'a> {
    _bytes: &'a [u8],
}

impl<'a> LocalOcr<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { _bytes: bytes }
    }
}

impl PageOcr for LocalOcr<'_> {
    fn recognize_layout(&mut self, _page: usize) -> Result<PageContent> {
        bail!("local PDF OCR is unavailable; use CLI tesseract via DocumentsConfig")
    }
}
