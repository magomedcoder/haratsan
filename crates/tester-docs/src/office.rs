use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use std::io::{Cursor, Read};
use std::path::Path;

pub fn canonical_format(format: &str) -> String {
    let format = format.trim().trim_start_matches('.').to_ascii_lowercase();
    match format.as_str() {
        "markdown" => "md".to_string(),
        "htm" => "html".to_string(),
        "text" => "txt".to_string(),
        "mml" => "mathml".to_string(),
        "tex" => "latex".to_string(),
        _ => format,
    }
}

pub fn format_of(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(canonical_format)
}

pub fn convert(input: &[u8], from: &str, to: &str, base: &Path) -> Result<Vec<u8>> {
    let from = canonical_format(from);
    let to = canonical_format(to);
    if from == to {
        bail!("source and target are both '{to}'");
    }

    let stripped;
    let input = if from == "md" {
        let markdown = std::str::from_utf8(input).context("Markdown is not UTF-8")?;
        stripped = strip_html_comments(markdown);
        stripped.as_bytes()
    } else {
        input
    };
    let result = match (from.as_str(), to.as_str()) {

        ("outline", _) => libreoffice_pure::impress_convert_bytes(input, "txt", &to),

        ("csv", "odb") => libreoffice_pure::base_convert_bytes(input, "csv", "odb"),

        ("md", "pdf") => {
            let markdown = std::str::from_utf8(input).context("Markdown is not UTF-8")?;
            return markdown_to_pdf(markdown, base);
        }
        _ => libreoffice_pure::convert_bytes(input, &from, &to),
    };
    result.map_err(|err| anyhow!("{from} to {to}: {err}"))
}

pub fn strip_html_comments(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut fence: Option<&str> = None;
    let mut in_comment = false;
    for line in markdown.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if !in_comment {
            if let Some(marker) = fence {
                if trimmed.starts_with(marker) {
                    fence = None;
                }
                out.push_str(line);
                continue;
            }
            if let Some(marker) = ["```", "~~~"].into_iter().find(|m| trimmed.starts_with(m)) {
                fence = Some(marker);
                out.push_str(line);
                continue;
            }
        }
        let mut rest = line;
        let mut in_code_span = false;
        while !rest.is_empty() {
            if in_comment {
                match rest.find("-->") {
                    Some(end) => {
                        rest = &rest[end + 3..];
                        in_comment = false;
                    }
                    None => rest = "",
                }
                continue;
            }
            let open = rest.find("<!--");
            let tick = rest.find('`');
            match (open, tick) {
                (Some(open), Some(tick)) if tick < open || in_code_span => {
                    out.push_str(&rest[..=tick]);
                    rest = &rest[tick + 1..];
                    in_code_span = !in_code_span;
                }
                (Some(open), _) if !in_code_span => {
                    out.push_str(&rest[..open]);
                    rest = &rest[open + 4..];
                    in_comment = true;
                }
                _ => {
                    out.push_str(rest);
                    rest = "";
                }
            }
        }
    }
    out
}

fn markdown_to_pdf(markdown: &str, base: &Path) -> Result<Vec<u8>> {

    libreoffice_pure::markdown_to_pdf_bytes(base.join("document.md"), markdown.as_bytes())
        .map_err(|err| anyhow!("md to pdf: {err}"))
}

const READABLE: &[&str] = &[
    "odt", "docx", "doc", "ods", "xlsx", "xls", "odp", "pptx", "ppt", "odg",
];

const COMPOUND_FILE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

pub fn document_format_of(path: &Path) -> Option<String> {
    format_of(path).filter(|format| READABLE.contains(&format.as_str()))
}

pub fn readable_format(path: &Path, bytes: &[u8]) -> Option<String> {
    if !bytes.starts_with(b"PK\x03\x04") && !bytes.starts_with(&COMPOUND_FILE) {
        return None;
    }
    if let Some(format) = document_format_of(path) {
        return Some(format);
    }

    if bytes
        .get(..128)
        .is_some_and(|head| contains(head, b"opendocument.graphics"))
    {
        return Some("odg".to_string());
    }
    libreoffice_pure::sniff_format_from_bytes(bytes)
        .filter(|format| READABLE.contains(&format.as_str()))
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

pub fn extract_text(bytes: &[u8], format: &str) -> Result<String> {
    let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match format {

        "ods" | "xlsx" | "xls" => {
            spreadsheet_markdown(bytes).or_else(|_| to_markdown(bytes, format))
        }
        "odp" | "odg" => odf_page_text(bytes),
        "docx" => {
            let accepted = libreoffice_pure::accept_all_tracked_changes_docx_bytes(bytes).ok();
            to_markdown(accepted.as_deref().unwrap_or(bytes), format)
        }
        _ => to_markdown(bytes, format),
    }));
    read.map_err(|_| anyhow!("the {format} reader failed on this document"))?
}

fn to_markdown(bytes: &[u8], format: &str) -> Result<String> {
    let markdown = libreoffice_pure::convert_bytes(bytes, format, "md")
        .map_err(|err| anyhow!("{format} to md: {err}"))?;
    Ok(String::from_utf8_lossy(&markdown).into_owned())
}

fn spreadsheet_markdown(bytes: &[u8]) -> Result<String> {
    use calamine::Reader;

    let mut workbook = calamine::open_workbook_auto_from_rs(Cursor::new(bytes.to_vec()))?;
    let names = workbook.sheet_names();
    let mut out = String::new();
    for name in &names {
        let range = workbook.worksheet_range(name)?;
        if range.is_empty() {
            continue;
        }
        if names.len() > 1 {
            out.push_str(&format!("## {name}\n\n"));
        }
        for (index, row) in range.rows().enumerate() {
            out.push('|');
            for cell in row {
                let text = cell.to_string().replace('|', "\\|").replace('\n', " ");
                out.push_str(&format!(" {text} |"));
            }
            out.push('\n');
            if index == 0 {
                out.push('|');
                out.push_str(&" --- |".repeat(row.len()));
                out.push('\n');
            }
        }
        out.push('\n');
    }
    Ok(out.trim_end().to_string())
}

fn odf_page_text(bytes: &[u8]) -> Result<String> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut xml = String::new();
    archive
        .by_name("content.xml")
        .context("no content.xml in the package")?
        .read_to_string(&mut xml)?;
    page_text(&xml)
}

fn page_text(xml: &str) -> Result<String> {
    use quick_xml::events::{BytesStart, Event};

    fn heading(out: &mut String, page: usize, start: &BytesStart) {
        let name = start
            .try_get_attribute("draw:name")
            .ok()
            .flatten()
            .and_then(|attr| {
                attr.normalized_value(quick_xml::XmlVersion::Implicit1_0)
                    .ok()
                    .map(|name| name.into_owned())
            })
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| format!("Page {page}"));
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("## {name}\n\n"));
    }

    let mut reader = quick_xml::Reader::from_str(xml);
    let mut out = String::new();
    let mut line = String::new();
    let (mut page, mut lists, mut notes, mut paragraphs) = (0, 0, 0, 0);
    loop {
        match reader.read_event()? {
            Event::Start(start) => match start.name().as_ref() {
                "draw:page" => {
                    page += 1;
                    heading(&mut out, page, &start);
                }
                "presentation:notes" => notes += 1,
                "text:list" => lists += 1,
                "text:p" | "text:h" => {
                    paragraphs += 1;
                    line.clear();
                }
                _ => {}
            },
            Event::Empty(empty) => match empty.name().as_ref() {
                "draw:page" => {
                    page += 1;
                    heading(&mut out, page, &empty);
                }
                "text:s" | "text:line-break" if paragraphs > 0 => line.push(' '),
                "text:tab" if paragraphs > 0 => line.push('\t'),
                _ => {}
            },
            Event::End(end) => match end.name().as_ref() {
                "presentation:notes" => notes -= 1,
                "text:list" => lists -= 1,
                "text:p" | "text:h" => {
                    paragraphs -= 1;
                    let text = line.trim();
                    if notes == 0 && !text.is_empty() {
                        if lists > 0 {
                            out.push_str("- ");
                        }
                        out.push_str(text);
                        out.push('\n');
                    }
                    line.clear();
                }
                _ => {}
            },
            Event::Text(text) if paragraphs > 0 => line.push_str(&text.xml10_content()),
            Event::GeneralRef(reference) if paragraphs > 0 => {
                if let Ok(Some(c)) = reference.resolve_char_ref() {
                    line.push(c);
                } else if let Some(c) = match reference.as_ref() {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" => Some('\''),
                    _ => None,
                } {
                    line.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }
    Ok(out.trim_end().to_string())
}

#[derive(Debug, Deserialize)]
pub struct ConvertRequest {

    pub target: String,

    pub source: Option<String>,

    pub content: Option<String>,

    pub format: Option<String>,
    #[serde(default = "crate::paths::overwrite_default")]
    pub overwrite: bool,
}

#[derive(Debug, Serialize)]
pub struct ConvertResponse {
    pub target: String,
    pub format: String,
    pub bytes_written: usize,
    pub overwritten: bool,
}

pub fn convert_in_workspace(workspace: &Path, request: &ConvertRequest) -> Result<ConvertResponse> {
    let target = crate::paths::resolve_workspace_path(workspace, &request.target)?;
    let source = request
        .source
        .as_deref()
        .map(|source| crate::paths::resolve_workspace_path(workspace, source))
        .transpose()?;
    convert_file(workspace, request, source.as_deref(), &target)
}

pub fn command_target(source: &str, target: &str) -> String {
    let bare_format = !target.contains(['/', '\\'])
        && target
            .trim_start_matches('.')
            .chars()
            .all(|c| c.is_ascii_alphanumeric())
        && !target.trim_start_matches('.').is_empty()
        && (target.starts_with('.') || !target.contains('.'));
    if bare_format {
        Path::new(source)
            .with_extension(target.trim_start_matches('.'))
            .to_string_lossy()
            .into_owned()
    } else {
        target.to_string()
    }
}

pub fn convert_file(
    workspace: &Path,
    request: &ConvertRequest,
    source: Option<&Path>,
    target: &Path,
) -> Result<ConvertResponse> {
    let to = format_of(target)
        .with_context(|| format!("target '{}' has no extension", request.target))?;
    let (input, from) =
        match (source, &request.content) {
            (Some(_), Some(_)) => bail!("give either 'source' or 'content', not both"),
            (None, None) => bail!("give 'source' or 'content'"),
            (Some(source), None) => {
                let from = match &request.format {
                    Some(format) => canonical_format(format),
                    None => format_of(source)
                        .with_context(|| "source has no extension; pass 'format'")?,
                };
                let input = std::fs::read(source)
                    .with_context(|| format!("failed to read {}", source.display()))?;
                (input, from)
            }
            (None, Some(content)) => {
                let from =
                    request.format.as_deref().map(canonical_format).context(
                        "'content' needs a 'format' (md, html, csv, outline, svg, latex)",
                    )?;
                (content.clone().into_bytes(), from)
            }
        };

    let existed = target.exists();
    if existed && !request.overwrite {
        bail!(
            "{} already exists (the request passed \"overwrite\": false)",
            request.target
        );
    }
    let base = source
        .and_then(Path::parent)
        .or_else(|| target.parent())
        .unwrap_or(workspace);
    let bytes = convert(&input, &from, &to, base)?;

    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("failed to create {}", parent.display()))?;
    }
    std::fs::write(target, &bytes)
        .with_context(|| format!("failed to write {}", target.display()))?;

    Ok(ConvertResponse {
        target: target
            .strip_prefix(workspace)
            .unwrap_or(target)
            .to_string_lossy()
            .replace('\\', "/"),
        format: to,
        bytes_written: bytes.len(),
        overwritten: existed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_zip_with_mimetype(bytes: &[u8], mimetype: &str) -> bool {
        bytes.starts_with(b"PK\x03\x04")
            && bytes
                .windows(mimetype.len())
                .any(|window| window == mimetype.as_bytes())
    }

    fn is_pdf(bytes: &[u8]) -> bool {
        bytes.starts_with(b"%PDF-")
    }

    fn render(content: &str, from: &str, to: &str) -> Vec<u8> {
        convert(content.as_bytes(), from, to, Path::new(".")).unwrap()
    }

    #[test]
    fn html_comments_are_stripped_from_markdown_outside_code() {
        let markdown = "<!--\nSPDX licence\n-->\n# Title\n\nText <!-- note --> here.\n\n\
                        Inline `<!-- kept -->` code.\n\n```html\n<!-- kept too -->\n```\n";
        let stripped = strip_html_comments(markdown);
        assert!(!stripped.contains("SPDX"), "{stripped}");
        assert!(!stripped.contains("note"), "{stripped}");
        assert!(stripped.contains("# Title"), "{stripped}");
        assert!(stripped.contains("Text  here."), "{stripped}");
        assert!(stripped.contains("`<!-- kept -->`"), "{stripped}");
        assert!(stripped.contains("<!-- kept too -->"), "{stripped}");

        let pdf = render(markdown, "md", "pdf");
        let text = libreoffice_pure::pdf_to_txt_bytes(&pdf).unwrap();
        assert!(!String::from_utf8_lossy(&text).contains("SPDX"));
    }

    #[test]
    fn a_bare_format_targets_the_source_with_that_extension() {
        assert_eq!(command_target("doc/report.md", "pdf"), "doc/report.pdf");
        assert_eq!(command_target("report.md", ".ODT"), "report.ODT");
        assert_eq!(
            command_target("report.md", "out/report.pdf"),
            "out/report.pdf"
        );
        assert_eq!(command_target("report.md", "final.pdf"), "final.pdf");
        assert_eq!(command_target("slides.odp", "out/pdf"), "out/pdf");
    }

    #[test]
    fn convert_in_workspace_confines_both_paths() {
        let workspace = tempfile::tempdir().unwrap();
        std::fs::write(workspace.path().join("a.md"), "# A\n").unwrap();
        let request = |source: &str, target: &str| ConvertRequest {
            target: target.to_string(),
            source: Some(source.to_string()),
            content: None,
            format: None,
            overwrite: true,
        };
        let response = convert_in_workspace(workspace.path(), &request("a.md", "a.pdf")).unwrap();
        assert_eq!(response.target, "a.pdf");
        assert!(convert_in_workspace(workspace.path(), &request("a.md", "../a.pdf")).is_err());
        assert!(
            convert_in_workspace(workspace.path(), &request("/etc/hosts.md", "b.pdf")).is_err()
        );
    }

    #[test]
    fn canonical_format_folds_aliases_and_dots() {
        assert_eq!(canonical_format(".Markdown"), "md");
        assert_eq!(canonical_format("ODT"), "odt");
        assert_eq!(canonical_format("tex"), "latex");
        assert_eq!(format_of(Path::new("a/b.PPTX")).as_deref(), Some("pptx"));
        assert_eq!(format_of(Path::new("README")), None);
    }

    #[test]
    fn markdown_renders_to_a_text_document_and_pdf() {
        let markdown = "# Report\n\nSome *text*.\n\n- one\n- two\n";
        let odt = render(markdown, "md", "odt");
        assert!(is_zip_with_mimetype(
            &odt,
            "application/vnd.oasis.opendocument.text"
        ));
        assert!(is_pdf(&render(markdown, "md", "pdf")));
        assert!(render(markdown, "md", "docx").starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn csv_renders_to_a_spreadsheet_with_formulas() {
        let csv = "Item,Cost\nA,2\nB,3\nTotal,=SUM(B2:B3)\n";
        let ods = render(csv, "csv", "ods");
        assert!(is_zip_with_mimetype(
            &ods,
            "application/vnd.oasis.opendocument.spreadsheet"
        ));
        assert!(is_pdf(&render(csv, "csv", "pdf")));
        assert!(render(csv, "csv", "xlsx").starts_with(b"PK\x03\x04"));
    }

    #[test]
    fn an_outline_renders_to_a_presentation() {
        let outline = "# Welcome\n- first point\n- second point\n# Next\n- more\n";
        let odp = render(outline, "outline", "odp");
        assert!(is_zip_with_mimetype(
            &odp,
            "application/vnd.oasis.opendocument.presentation"
        ));
        assert!(is_pdf(&render(outline, "outline", "pdf")));

        let mut content = String::new();
        std::io::Read::read_to_string(
            &mut zip::ZipArchive::new(std::io::Cursor::new(&odp))
                .unwrap()
                .by_name("content.xml")
                .unwrap(),
            &mut content,
        )
        .unwrap();
        assert!(content.contains(r#"draw:name="Welcome""#), "{content}");
        assert!(
            content.contains("<text:p>second point</text:p>"),
            "{content}"
        );
        assert!(content.contains(r#"draw:name="Next""#), "{content}");
    }

    #[test]
    fn svg_renders_to_a_drawing() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect x="10" y="10" width="80" height="40" fill="blue"/><text x="20" y="80">Hi</text></svg>"#;
        let odg = render(svg, "svg", "odg");
        assert!(is_zip_with_mimetype(
            &odg,
            "application/vnd.oasis.opendocument.graphics"
        ));
        assert!(is_pdf(&render(svg, "svg", "pdf")));
    }

    #[test]
    fn a_document_converts_to_pdf() {
        let odt = render("# Title\n\nBody.\n", "md", "odt");
        assert!(is_pdf(
            &convert(&odt, "odt", "pdf", Path::new(".")).unwrap()
        ));
    }

    #[test]
    fn unsupported_conversions_are_errors() {
        assert!(convert(b"x", "md", "md", Path::new(".")).is_err());
        assert!(convert(b"x", "bogus", "pdf", Path::new(".")).is_err());
    }

    #[test]
    fn convert_file_writes_the_target_and_refuses_to_overwrite_when_asked() {
        let workspace = tempfile::tempdir().unwrap();
        let target = workspace.path().join("out/report.odt");
        let request = ConvertRequest {
            target: "out/report.odt".to_string(),
            source: None,
            content: Some("# Hello\n".to_string()),
            format: Some("markdown".to_string()),
            overwrite: false,
        };
        let response = convert_file(workspace.path(), &request, None, &target).unwrap();
        assert_eq!(response.target, "out/report.odt");
        assert_eq!(response.format, "odt");
        assert!(!response.overwritten);
        assert_eq!(
            std::fs::metadata(&target).unwrap().len() as usize,
            response.bytes_written
        );

        let err = convert_file(workspace.path(), &request, None, &target).unwrap_err();
        assert!(err.to_string().contains("already exists"), "{err}");

        let pdf = workspace.path().join("out/report.pdf");
        let to_pdf = ConvertRequest {
            target: "out/report.pdf".to_string(),
            source: Some("out/report.odt".to_string()),
            content: None,
            format: None,
            overwrite: true,
        };
        convert_file(workspace.path(), &to_pdf, Some(&target), &pdf).unwrap();
        assert!(is_pdf(&std::fs::read(&pdf).unwrap()));
    }

    #[test]
    fn documents_are_recognised_by_extension_or_content() {
        let odt = render("# Notes\n", "md", "odt");
        assert_eq!(
            readable_format(Path::new("a/notes.ODT"), &odt).as_deref(),
            Some("odt")
        );

        for (bytes, format) in [
            (odt.clone(), "odt"),
            (render("# Notes\n", "md", "docx"), "docx"),
            (render("A,B\n1,2\n", "csv", "ods"), "ods"),
            (render("A,B\n1,2\n", "csv", "xlsx"), "xlsx"),
            (render("# Slide\n- point\n", "outline", "odp"), "odp"),
            (
                render(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20"><rect x="1" y="1" width="5" height="5"/></svg>"#,
                    "svg",
                    "odg",
                ),
                "odg",
            ),
        ] {
            assert_eq!(
                readable_format(Path::new("download"), &bytes).as_deref(),
                Some(format)
            );
        }

        assert_eq!(readable_format(Path::new("notes.doc"), b"plain text"), None);
        assert_eq!(readable_format(Path::new("a.zip"), b"PK\x03\x04"), None);
        assert_eq!(
            document_format_of(Path::new("new.Docx")).as_deref(),
            Some("docx")
        );
        assert_eq!(document_format_of(Path::new("notes.md")), None);
    }

    #[test]
    fn a_text_document_reads_as_markdown() {
        let markdown = "# Report\n\nThe codename is *Apricot*.\n\n- one\n- two\n";
        for format in ["odt", "docx"] {
            let text = extract_text(&render(markdown, "md", format), format).unwrap();
            assert!(text.contains("Report"), "{format}: {text}");
            assert!(text.contains("Apricot"), "{format}: {text}");
            assert!(text.contains("two"), "{format}: {text}");
        }
    }

    #[test]
    fn a_spreadsheet_reads_as_a_table_with_stored_results() {
        let csv = "Item,Cost\nA,2\nB,3\nTotal,=SUM(B2:B3)\n";
        let xlsx = extract_text(&render(csv, "csv", "xlsx"), "xlsx").unwrap();
        assert!(
            xlsx.starts_with("| Item | Cost |\n| --- | --- |\n"),
            "{xlsx}"
        );
        assert!(xlsx.contains("| B | 3 |"), "{xlsx}");
        assert!(xlsx.contains("| Total | 5 |"), "{xlsx}");

        let ods = extract_text(&render(csv, "csv", "ods"), "ods").unwrap();
        assert!(ods.contains("| A | 2 |"), "{ods}");
    }

    #[test]
    fn a_presentation_reads_slide_by_slide_with_its_lists() {
        let outline = "# Welcome\n- first point\n- second point\n# Next\n- more\n";
        let odp = extract_text(&render(outline, "outline", "odp"), "odp").unwrap();
        let welcome = odp.find("## Welcome").expect(&odp);
        let first = odp.find("first point").expect(&odp);
        let next = odp.find("## Next").expect(&odp);
        let more = odp.find("more").expect(&odp);
        assert!(welcome < first && first < next && next < more, "{odp}");
        assert!(odp.contains("second point"), "{odp}");
    }

    #[test]
    fn a_drawing_reads_its_text() {
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="200" height="100"><rect x="10" y="10" width="80" height="40" fill="blue"/><text x="20" y="80">Hi there</text></svg>"#;
        let odg = extract_text(&render(svg, "svg", "odg"), "odg").unwrap();
        assert!(odg.contains("Hi there"), "{odg}");
    }

    #[test]
    fn page_text_skips_notes_and_resolves_spaces_and_entities() {
        let xml = r#"<office:document-content><office:body><office:drawing>
            <draw:page draw:name=""><draw:frame><draw:text-box>
              <text:p>Fish<text:s/>&amp;<text:s/>chips</text:p>
            </draw:text-box></draw:frame>
            <presentation:notes><draw:frame><draw:text-box>
              <text:p>a note</text:p>
            </draw:text-box></draw:frame></presentation:notes></draw:page>
            <draw:page draw:name="Second"/>
            </office:drawing></office:body></office:document-content>"#;
        assert_eq!(
            page_text(xml).unwrap(),
            "## Page 1\n\nFish & chips\n\n## Second"
        );
    }

    #[test]
    fn a_damaged_document_is_an_error() {
        for format in ["odt", "docx", "ods", "odp"] {
            assert!(extract_text(b"PK\x03\x04 not a package", format).is_err());
        }
    }

    #[test]
    fn convert_file_needs_exactly_one_input() {
        let workspace = tempfile::tempdir().unwrap();
        let target = workspace.path().join("a.odt");
        let mut request = ConvertRequest {
            target: "a.odt".to_string(),
            source: None,
            content: None,
            format: Some("md".to_string()),
            overwrite: true,
        };
        assert!(convert_file(workspace.path(), &request, None, &target).is_err());
        request.content = Some("# x".to_string());
        let source = workspace.path().join("a.md");
        std::fs::write(&source, "# x").unwrap();
        assert!(convert_file(workspace.path(), &request, Some(&source), &target).is_err());
        let content_without_format = ConvertRequest {
            target: "a.odt".to_string(),
            source: None,
            content: Some("# x".to_string()),
            format: None,
            overwrite: true,
        };
        let err =
            convert_file(workspace.path(), &content_without_format, None, &target).unwrap_err();
        assert!(err.to_string().contains("format"), "{err}");
    }
}
