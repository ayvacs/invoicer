/**
 * PDF.rs
 * Helpers for generating PDFs from text.
 */


use printpdf::{
    BuiltinFont, Mm, Op, PdfDocument, PdfPage, PdfSaveOptions, PdfFontHandle, Point, Pt, TextItem,
};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const LEFT_MARGIN_MM: f32 = 18.0;
const TOP_MARGIN_MM: f32 = 275.0;
const LINE_SPACING_MM: f32 = 6.0;
const MAX_CHARS_PER_LINE: usize = 82;


pub(super) fn create_invoice_pdf(invoice_text: &str) -> Vec<u8>
{
    let mut document = PdfDocument::new("Invoice");
    let mut lines = vec!["INVOICE".to_string(), String::new()];

    for line in invoice_text.lines()
    {
        lines.extend(wrap_line(line));
    }

    // Keep each page to a readable number of lines, more text starts a newpage
    let lines_per_page = 42;
    let pages = lines
        .chunks(lines_per_page)
        .map(|page_lines| make_page(page_lines))
        .collect();

    document.with_pages(pages);
    document.save(&PdfSaveOptions::default(), &mut Vec::new())
}

fn make_page(lines: &[String]) -> PdfPage
{
    let mut operations = Vec::new();

    for (line_index, line) in lines.iter().enumerate() {
        let y_position = TOP_MARGIN_MM - line_index as f32 * LINE_SPACING_MM;

        operations.push(Op::StartTextSection);
        operations.push(Op::SetTextCursor {
            pos: Point::new(Mm(LEFT_MARGIN_MM), Mm(y_position)),
        });
        operations.push(Op::SetFont {
            font: PdfFontHandle::Builtin(BuiltinFont::Helvetica),
            size: Pt(if line_index == 0 && line == "INVOICE" { 20.0 } else { 11.0 }),
        });
        operations.push(Op::ShowText {
            items: vec![TextItem::Text(line.clone())],
        });
        operations.push(Op::EndTextSection);
    }

    PdfPage::new(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), operations)
}

// Wrap long input lines so they fit on the page, then replace characters that
// the built-in PDF font cannot display with a question mark
fn wrap_line(line: &str) -> Vec<String> {
    let safe_line: String = line
        .chars()
        .map(|character| if supports_helvetica(character) { character } else { '?' })
        .collect();

    if safe_line.is_empty() {
        return vec![String::new()];
    }

    let mut wrapped = Vec::new();
    let mut current = String::new();

    for word in safe_line.split_whitespace()
    {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > MAX_CHARS_PER_LINE
        {
            wrapped.push(current);
            current = String::new();
        }

        if word.chars().count() > MAX_CHARS_PER_LINE
        {
            if !current.is_empty()
            {
                wrapped.push(current);
                current = String::new();
            }
            let mut word_chars = word.chars();
            loop {
                let part: String = word_chars.by_ref().take(MAX_CHARS_PER_LINE).collect();
                if part.is_empty() {
                    break;
                }
                if word_chars.as_str().is_empty() {
                    current = part;
                } else {
                    wrapped.push(part);
                }
            }
        }
        else
        {
            if !current.is_empty()
            {
                current.push(' ');
            }
            current.push_str(word);
        }
    }

    if !current.is_empty()
    {
        wrapped.push(current);
    }

    wrapped
}

// The built-in Helvetica font covers ASCII and the common Windows-1252 set.
fn supports_helvetica(character: char) -> bool
{
    character.is_ascii()
        || ('\u{00A0}'..='\u{00FF}').contains(&character)
        || matches!(
            character,
            '€' | '‚' | 'ƒ' | '„' | '…' | '†' | '‡' | 'ˆ' | '‰' | 'Š' | '‹' | 'Œ'
                | 'Ž' | '‘' | '’' | '“' | '”' | '•' | '–' | '—' | '˜' | '™' | 'š' | '›'
                | 'œ' | 'ž' | 'Ÿ'
        )
}
