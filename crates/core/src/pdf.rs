use anyhow::{anyhow, bail, Result};
use std::panic::catch_unwind;
use unpdf::render::to_markdown;
use unpdf::{Document, Error, RenderOptions};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PdfText {
    pub markdown: String,
    pub plain_text: String,
    /// Set if some of the PDF's text may be missing.
    pub warning: Option<String>,
}

/// Extracts the selectable text of a PDF.
pub fn extract_pdf(bytes: &[u8]) -> Result<PdfText> {
    // PDFs come from anywhere and can be malformed in ways the parser does not
    // expect, so a crash on one file is reported like any other error.
    catch_unwind(|| extract(bytes))
        .unwrap_or_else(|_| bail!("The PDF could not be read. It may be damaged"))
}

fn extract(bytes: &[u8]) -> Result<PdfText> {
    let document = unpdf::parse_bytes(bytes).map_err(|error| match error {
        Error::Encrypted | Error::InvalidPassword => anyhow!("The PDF is password-protected"),
        error => anyhow!(error).context("The PDF could not be read. It may be damaged"),
    })?;

    let pages_without_text = document
        .pages
        .iter()
        .filter(|page| page.plain_text().trim().is_empty())
        .count();

    if pages_without_text == document.pages.len() {
        bail!("The PDF has no selectable text. It may be scanned, and OCR is not supported yet");
    }

    Ok(PdfText {
        markdown: to_markdown(&document, &RenderOptions::default())?,
        plain_text: document.plain_text(),
        warning: find_missing_text(&document, pages_without_text),
    })
}

fn find_missing_text(document: &Document, pages_without_text: usize) -> Option<String> {
    let quality = &document.extraction_quality;

    let is_damaged = quality.pages_incomplete
        || quality.undecodable_content_streams > 0
        || quality.damaged_font_pages > 0;
    let is_unreadable = quality.suppressed_text_runs > 0 || quality.replacement_char_count > 0;

    if is_damaged {
        Some("the PDF is damaged, so some text may be missing".to_string())
    } else if is_unreadable {
        Some("some text in the PDF could not be read and may be missing".to_string())
    } else if pages_without_text > 0 {
        Some(format!(
            "{pages_without_text} of {} pages have no selectable text",
            document.pages.len()
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEXT_PDF: &[u8] = include_bytes!("../tests/fixtures/text.pdf");
    const SCANNED_PDF: &[u8] = include_bytes!("../tests/fixtures/scanned.pdf");

    #[test]
    fn extracts_text_from_every_page() {
        let pdf = extract_pdf(TEXT_PDF).unwrap();

        for text in [&pdf.markdown, &pdf.plain_text] {
            assert!(text.contains("Quarterly Report – Köln"));
            assert!(text.contains("Page two"));
        }
        assert_eq!(pdf.warning, None);
    }

    #[test]
    fn keeps_table_rows_apart() {
        let pdf = extract_pdf(TEXT_PDF).unwrap();

        assert!(pdf.markdown.contains("| Rent | 1200 |\n| Power | 85 |"));
        assert!(pdf.plain_text.contains("Rent\t1200\nPower\t85"));
    }

    #[test]
    fn reads_columns_one_after_the_other() {
        let markdown = extract_pdf(TEXT_PDF).unwrap().markdown;
        let position = |text| markdown.find(text).unwrap();

        assert!(position("LEFT-START") < position("LEFT-END"));
        assert!(position("LEFT-END") < position("RIGHT-START"));
        assert!(position("RIGHT-START") < position("RIGHT-END"));
    }

    #[test]
    fn explains_that_a_scanned_pdf_has_no_text() {
        let error = extract_pdf(SCANNED_PDF).unwrap_err();

        assert!(error.to_string().contains("no selectable text"));
    }

    #[test]
    fn rejects_files_that_are_not_pdfs() {
        assert!(extract_pdf(b"not a pdf").is_err());
        assert!(extract_pdf(b"").is_err());
    }
}
