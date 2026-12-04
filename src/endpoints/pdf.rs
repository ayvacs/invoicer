/**
 * PDF.rs
 * Generates styled, multi-page invoice PDFs from structured or freeform requests.
 */

use super::invoices::{CreateInvoiceRequest, LineItem, PartyInput};
use printpdf::{
    BuiltinFont, Color, Line, LinePoint, Mm, Op, PaintMode, PdfDocument, PdfFontHandle, PdfPage,
    PdfSaveOptions, Point, Pt, Rect, Rgb, TextItem, WindingOrder,
};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const MARGIN_LEFT_MM: f32 = 15.0;
const MARGIN_RIGHT_MM: f32 = 15.0;
const CONTENT_WIDTH_MM: f32 = PAGE_WIDTH_MM - MARGIN_LEFT_MM - MARGIN_RIGHT_MM;
const CONTENT_RIGHT_MM: f32 = PAGE_WIDTH_MM - MARGIN_RIGHT_MM;
const TOP_START_MM: f32 = 280.0;
const BOTTOM_MARGIN_MM: f32 = 20.0;
const PT_TO_MM: f32 = 25.4 / 72.0;

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb(Rgb::new(
        f32::from(r) / 255.0,
        f32::from(g) / 255.0,
        f32::from(b) / 255.0,
        None,
    ))
}

// Palette
fn color_navy()     -> Color { rgb(27, 54, 93)    }
fn color_accent()   -> Color { rgb(43, 108, 176)  }
fn color_charcoal() -> Color { rgb(26, 32, 44)    }
fn color_muted()    -> Color { rgb(100, 116, 139) }
fn color_border()   -> Color { rgb(226, 232, 240) }
fn color_row_alt()  -> Color { rgb(248, 250, 252) }
fn color_soft_bg()  -> Color { rgb(241, 245, 249) }
fn color_white()    -> Color { rgb(255, 255, 255) }

pub(super) fn create_invoice_pdf(request: &CreateInvoiceRequest) -> Vec<u8>
{
    let doc_title = request
        .invoice_number
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .map(|num| format!("Invoice {}", num.trim()))
        .unwrap_or_else(|| "Invoice".to_string());

    let mut document = PdfDocument::new(&doc_title);
    let mut builder = PdfBuilder::new();

    let currency = request
        .currency
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("$");

    render_header(&mut builder, request);
    render_parties(&mut builder, request);

    if let Some(text) = request.text.as_deref().filter(|s| !s.trim().is_empty()) {
        render_freeform_text(&mut builder, text, !request.items.is_empty());
    }

    if !request.items.is_empty() {
        render_items_table(&mut builder, &request.items, currency);
    }

    if should_render_totals(request) {
        render_totals(&mut builder, request, currency);
    }

    if let Some(payment) = request
        .payment_instructions
        .as_deref()
        .filter(|s| !s.trim().is_empty())
    {
        render_text_section(&mut builder, "PAYMENT INSTRUCTIONS", payment);
    }

    if let Some(notes) = request.notes.as_deref().filter(|s| !s.trim().is_empty()) {
        render_text_section(&mut builder, "NOTES", notes);
    }

    if let Some(terms) = request.terms.as_deref().filter(|s| !s.trim().is_empty()) {
        render_text_section(&mut builder, "TERMS & CONDITIONS", terms);
    }

    let pages = builder.finish(request);
    document.with_pages(pages);
    document.save(&PdfSaveOptions::default(), &mut Vec::new())
}

struct PdfBuilder
{
    pages: Vec<Vec<Op>>,
    ops: Vec<Op>,
    y: f32,
}

impl PdfBuilder
{
    fn new() -> Self {
        let mut builder = Self {
            pages: Vec::new(),
            ops: Vec::new(),
            y: TOP_START_MM,
        };
        // Top accent bar on page 1
        builder.fill_rect(0.0, PAGE_HEIGHT_MM - 3.5, PAGE_WIDTH_MM, 3.5, color_navy());
        builder
    }

    fn new_page(&mut self) {
        let finished = std::mem::take(&mut self.ops);
        self.pages.push(finished);
        self.y = TOP_START_MM;
        // Subtle top accent bar on continuation pages
        self.fill_rect(0.0, PAGE_HEIGHT_MM - 1.5, PAGE_WIDTH_MM, 1.5, color_navy());
    }

    fn ensure_space(&mut self, needed_mm: f32) -> bool {
        if self.y - needed_mm < BOTTOM_MARGIN_MM {
            self.new_page();
            true
        } else {
            false
        }
    }

    fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        self.ops.push(Op::SaveGraphicsState);
        self.ops.push(Op::SetFillColor { col: color });
        self.ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Mm(x).into(),
                y: Mm(y).into(),
                width: Mm(width).into(),
                height: Mm(height).into(),
                mode: Some(PaintMode::Fill),
                winding_order: Some(WindingOrder::NonZero),
            },
        });
        self.ops.push(Op::RestoreGraphicsState);
    }

    fn draw_hline(&mut self, x1: f32, x2: f32, y: f32, thickness_pt: f32, color: Color) {
        self.ops.push(Op::SaveGraphicsState);
        self.ops.push(Op::SetOutlineThickness {
            pt: Pt(thickness_pt),
        });
        self.ops.push(Op::SetOutlineColor { col: color });
        self.ops.push(Op::DrawLine {
            line: Line {
                points: vec![
                    LinePoint {
                        p: Point::new(Mm(x1), Mm(y)),
                        bezier: false,
                    },
                    LinePoint {
                        p: Point::new(Mm(x2), Mm(y)),
                        bezier: false,
                    },
                ],
                is_closed: false,
            },
        });
        self.ops.push(Op::RestoreGraphicsState);
    }

    fn draw_text(&mut self, text: &str, x: f32, y: f32, size_pt: f32, bold: bool, color: Color) {
        let safe = sanitize_text(text);
        if safe.is_empty() {
            return;
        }
        let font = if bold {
            BuiltinFont::HelveticaBold
        } else {
            BuiltinFont::Helvetica
        };
        self.ops.push(Op::SaveGraphicsState);
        self.ops.push(Op::SetFillColor { col: color });
        self.ops.push(Op::StartTextSection);
        self.ops.push(Op::SetTextCursor {
            pos: Point::new(Mm(x), Mm(y)),
        });
        self.ops.push(Op::SetFont {
            font: PdfFontHandle::Builtin(font),
            size: Pt(size_pt),
        });
        self.ops.push(Op::ShowText {
            items: vec![TextItem::Text(safe)],
        });
        self.ops.push(Op::EndTextSection);
        self.ops.push(Op::RestoreGraphicsState);
    }

    fn draw_text_right(
        &mut self,
        text: &str,
        x_right: f32,
        y: f32,
        size_pt: f32,
        bold: bool,
        color: Color,
    ) {
        let safe = sanitize_text(text);
        let width = text_width_mm(&safe, size_pt, bold);
        self.draw_text(&safe, x_right - width, y, size_pt, bold, color);
    }

    fn finish(mut self, request: &CreateInvoiceRequest) -> Vec<PdfPage> {
        if !self.ops.is_empty() || self.pages.is_empty() {
            let last = std::mem::take(&mut self.ops);
            self.pages.push(last);
        }

        let total_pages = self.pages.len();
        let left_footer = request
            .footer
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .or_else(|| {
                request
                    .invoice_number
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .map(|n| format!("Invoice {}", n.trim()))
            })
            .unwrap_or_default();

        let mut pdf_pages = Vec::with_capacity(total_pages);
        for (idx, mut page_ops) in self.pages.into_iter().enumerate() {
            let mut footer_builder = PdfBuilder {
                pages: Vec::new(),
                ops: Vec::new(),
                y: 0.0,
            };
            footer_builder.draw_hline(MARGIN_LEFT_MM, CONTENT_RIGHT_MM, 14.0, 0.4, color_border());
            if !left_footer.is_empty() {
                footer_builder.draw_text(
                    &left_footer,
                    MARGIN_LEFT_MM,
                    9.5,
                    8.0,
                    false,
                    color_muted(),
                );
            }
            let page_label = format!("Page {} of {}", idx + 1, total_pages);
            footer_builder.draw_text_right(
                &page_label,
                CONTENT_RIGHT_MM,
                9.5,
                8.0,
                false,
                color_muted(),
            );
            page_ops.extend(footer_builder.ops);
            pdf_pages.push(PdfPage::new(
                Mm(PAGE_WIDTH_MM),
                Mm(PAGE_HEIGHT_MM),
                page_ops,
            ));
        }
        pdf_pages
    }
}

fn render_header(builder: &mut PdfBuilder, req: &CreateInvoiceRequest) {
    let top_y = builder.y;

    // Left column: Seller / From info
    let mut left_y = top_y;
    if let Some(from) = &req.from {
        let lines = party_lines(from);
        for (idx, line) in lines.iter().enumerate() {
            let (size, bold, color, step) = if idx == 0 {
                (14.5, true, color_navy(), 5.5)
            } else {
                (9.0, false, color_muted(), 4.2)
            };
            for wrapped in wrap_text_to_width(line, 92.0, size, bold) {
                builder.draw_text(&wrapped, MARGIN_LEFT_MM, left_y, size, bold, color.clone());
                left_y -= step;
            }
        }
    }

    // Right column: Document Title, Status Badge, Metadata
    let mut right_y = top_y;
    let title = req
        .title
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("INVOICE")
        .to_uppercase();
    builder.draw_text_right(&title, CONTENT_RIGHT_MM, right_y, 22.0, true, color_navy());
    right_y -= 7.5;

    if let Some(status) = req.status.as_deref().filter(|s| !s.trim().is_empty()) {
        let status_upper = status.trim().to_uppercase();
        let (bg, fg) = status_colors(&status_upper);
        let badge_text_w = text_width_mm(&status_upper, 8.0, true);
        let badge_w = badge_text_w + 6.0;
        let badge_h = 5.2;
        let badge_x = CONTENT_RIGHT_MM - badge_w;
        builder.fill_rect(badge_x, right_y - 1.3, badge_w, badge_h, bg);
        builder.draw_text(&status_upper, badge_x + 3.0, right_y + 0.3, 8.0, true, fg);
        right_y -= 7.0;
    }

    let meta_rows: [(&str, Option<&str>); 5] = [
        ("Invoice #:", req.invoice_number.as_deref()),
        ("Issue Date:", req.issue_date.as_deref()),
        ("Due Date:", req.due_date.as_deref()),
        ("PO #:", req.po_number.as_deref()),
        ("Terms:", req.payment_terms.as_deref()),
    ];

    for (label, value_opt) in meta_rows {
        if let Some(val) = value_opt.filter(|s| !s.trim().is_empty()) {
            let val_trimmed = val.trim();
            let val_w = text_width_mm(val_trimmed, 9.0, true);
            builder.draw_text_right(
                label,
                CONTENT_RIGHT_MM - val_w - 2.5,
                right_y,
                9.0,
                false,
                color_muted(),
            );
            builder.draw_text_right(
                val_trimmed,
                CONTENT_RIGHT_MM,
                right_y,
                9.0,
                true,
                color_charcoal(),
            );
            right_y -= 4.5;
        }
    }

    builder.y = left_y.min(right_y) - 3.0;
    builder.draw_hline(MARGIN_LEFT_MM, CONTENT_RIGHT_MM, builder.y, 0.5, color_border());
    builder.y -= 6.5;
}

fn status_colors(status: &str) -> (Color, Color) {
    match status {
        "PAID" | "SETTLED" | "COMPLETED" => (rgb(220, 252, 231), rgb(22, 101, 52)),
        "OVERDUE" | "VOID" | "CANCELLED" => (rgb(254, 226, 226), rgb(153, 27, 27)),
        "DUE" | "PENDING" | "UNPAID" => (rgb(254, 243, 199), rgb(146, 64, 14)),
        _ => (color_soft_bg(), color_navy()),
    }
}

fn render_parties(builder: &mut PdfBuilder, req: &CreateInvoiceRequest) {
    let bill_to = req.bill_to.as_ref().filter(|p| !p.is_empty());
    let ship_to = req.ship_to.as_ref().filter(|p| !p.is_empty());

    if bill_to.is_none() && ship_to.is_none() {
        return;
    }

    let start_y = builder.y;
    let col_width = if bill_to.is_some() && ship_to.is_some() {
        85.0
    } else {
        CONTENT_WIDTH_MM
    };

    let mut end_y = start_y;

    if let Some(party) = bill_to {
        let y = render_party_block(builder, "BILL TO", party, MARGIN_LEFT_MM, start_y, col_width);
        end_y = end_y.min(y);
    }

    if let Some(party) = ship_to {
        let x = if bill_to.is_some() {
            MARGIN_LEFT_MM + 95.0
        } else {
            MARGIN_LEFT_MM
        };
        let y = render_party_block(builder, "SHIP TO", party, x, start_y, col_width);
        end_y = end_y.min(y);
    }

    builder.y = end_y - 5.0;
}

fn render_party_block(
    builder: &mut PdfBuilder,
    heading: &str,
    party: &PartyInput,
    x: f32,
    start_y: f32,
    max_width: f32,
) -> f32 {
    let mut y = start_y;
    builder.draw_text(heading, x, y, 8.0, true, color_accent());
    y -= 4.5;

    for (idx, line) in party_lines(party).iter().enumerate() {
        let (size, bold, color, step) = if idx == 0 {
            (10.0, true, color_charcoal(), 4.5)
        } else {
            (9.0, false, color_muted(), 4.1)
        };
        for wrapped in wrap_text_to_width(line, max_width, size, bold) {
            builder.draw_text(&wrapped, x, y, size, bold, color.clone());
            y -= step;
        }
    }
    y
}

fn party_lines(party: &PartyInput) -> Vec<String> {
    match party {
        PartyInput::Text(s) => s
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect(),
        PartyInput::Details(d) => {
            let mut lines = Vec::new();
            if let Some(name) = d.name.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(name.trim().to_string());
            }
            if let Some(company) = d.company.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(company.trim().to_string());
            }
            if let Some(addr) = d.address.as_deref().filter(|s| !s.trim().is_empty()) {
                for l in addr.lines().map(str::trim).filter(|l| !l.is_empty()) {
                    lines.push(l.to_string());
                }
            }
            if let Some(email) = d.email.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(email.trim().to_string());
            }
            if let Some(phone) = d.phone.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(phone.trim().to_string());
            }
            if let Some(website) = d.website.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(website.trim().to_string());
            }
            if let Some(tax_id) = d.tax_id.as_deref().filter(|s| !s.trim().is_empty()) {
                lines.push(format!("Tax ID: {}", tax_id.trim()));
            }
            lines
        }
    }
}

fn render_freeform_text(builder: &mut PdfBuilder, text: &str, has_items: bool) {
    let font_size = if has_items { 9.5 } else { 10.0 };
    let line_height = if has_items { 4.4 } else { 4.8 };
    let text_x = if has_items {
        MARGIN_LEFT_MM
    } else {
        MARGIN_LEFT_MM + 4.0
    };
    let wrap_w = CONTENT_RIGHT_MM - text_x;

    if has_items {
        builder.ensure_space(10.0);
        builder.draw_text("DETAILS", MARGIN_LEFT_MM, builder.y, 8.0, true, color_accent());
        builder.y -= 4.8;
    }

    let wrapped_lines = wrap_text_to_width(text, wrap_w, font_size, false);
    for line in wrapped_lines {
        builder.ensure_space(line_height);
        if !has_items && !line.is_empty() {
            // Subtle vertical accent bar for standalone freeform invoices
            builder.fill_rect(
                MARGIN_LEFT_MM,
                builder.y - 1.2,
                1.0,
                line_height,
                color_accent(),
            );
        }
        if !line.is_empty() {
            builder.draw_text(&line, text_x, builder.y, font_size, false, color_charcoal());
        }
        builder.y -= line_height;
    }
    builder.y -= 4.5;
}

fn render_items_table(builder: &mut PdfBuilder, items: &[LineItem], currency: &str) {
    const DESC_X: f32 = MARGIN_LEFT_MM + 3.0;
    const DESC_WIDTH: f32 = 94.0;
    const QTY_RIGHT: f32 = MARGIN_LEFT_MM + 120.0;
    const PRICE_RIGHT: f32 = MARGIN_LEFT_MM + 148.0;
    const AMOUNT_RIGHT: f32 = CONTENT_RIGHT_MM - 3.0;

    let draw_table_header = |b: &mut PdfBuilder| {
        b.ensure_space(14.0);
        let header_h = 7.5;
        let rect_y = b.y - header_h + 2.0;
        b.fill_rect(MARGIN_LEFT_MM, rect_y, CONTENT_WIDTH_MM, header_h, color_navy());
        let text_y = rect_y + 2.4;
        b.draw_text("DESCRIPTION", DESC_X, text_y, 8.0, true, color_white());
        b.draw_text_right("QTY", QTY_RIGHT, text_y, 8.0, true, color_white());
        b.draw_text_right("UNIT PRICE", PRICE_RIGHT, text_y, 8.0, true, color_white());
        b.draw_text_right("AMOUNT", AMOUNT_RIGHT, text_y, 8.0, true, color_white());
        b.y = rect_y;
    };

    draw_table_header(builder);

    for (idx, item) in items.iter().enumerate() {
        let desc_lines = wrap_text_to_width(&item.description, DESC_WIDTH, 9.5, true);
        let detail_lines = item
            .details
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(|d| wrap_text_to_width(d, DESC_WIDTH, 8.5, false))
            .unwrap_or_default();

        let total_lines = desc_lines.len().max(1) + detail_lines.len();
        let row_h = (total_lines as f32 * 4.2 + 4.0).max(8.5);

        if builder.ensure_space(row_h) {
            draw_table_header(builder);
        }

        let row_bottom = builder.y - row_h;
        if idx % 2 == 1 {
            builder.fill_rect(
                MARGIN_LEFT_MM,
                row_bottom,
                CONTENT_WIDTH_MM,
                row_h,
                color_row_alt(),
            );
        }
        builder.draw_hline(MARGIN_LEFT_MM, CONTENT_RIGHT_MM, row_bottom, 0.35, color_border());

        let mut text_y = builder.y - 4.8;
        let first_line_y = text_y;

        for line in &desc_lines {
            builder.draw_text(line, DESC_X, text_y, 9.5, false, color_charcoal());
            text_y -= 4.2;
        }
        for line in &detail_lines {
            builder.draw_text(line, DESC_X, text_y, 8.5, false, color_muted());
            text_y -= 4.0;
        }

        let qty = item.quantity.unwrap_or(1.0);
        let unit_price = item.unit_price.unwrap_or_else(|| {
            if let Some(amt) = item.amount {
                if qty.abs() > 1e-9 {
                    amt / qty
                } else {
                    amt
                }
            } else {
                0.0
            }
        });
        let amount = item.amount.unwrap_or(qty * unit_price);

        let qty_str = match item.unit.as_deref().filter(|s| !s.trim().is_empty()) {
            Some(unit) => format!("{} {}", format_quantity(qty), unit.trim()),
            None => format_quantity(qty),
        };
        let price_str = format_money(unit_price, currency);
        let amount_str = format_money(amount, currency);

        builder.draw_text_right(&qty_str, QTY_RIGHT, first_line_y, 9.0, false, color_charcoal());
        builder.draw_text_right(
            &price_str,
            PRICE_RIGHT,
            first_line_y,
            9.0,
            false,
            color_charcoal(),
        );
        builder.draw_text_right(
            &amount_str,
            AMOUNT_RIGHT,
            first_line_y,
            9.0,
            true,
            color_charcoal(),
        );

        builder.y = row_bottom;
    }

    builder.y -= 6.0;
}

fn should_render_totals(req: &CreateInvoiceRequest) -> bool {
    !req.items.is_empty()
        || req.subtotal.is_some()
        || req.total.is_some()
        || req.tax_rate.is_some()
        || req.tax_amount.is_some()
        || req.discount.is_some()
        || req.discount_percent.is_some()
        || req.shipping.is_some()
        || req.amount_paid.is_some()
}

fn render_totals(builder: &mut PdfBuilder, req: &CreateInvoiceRequest, currency: &str) {
    let computed_subtotal: f64 = req
        .items
        .iter()
        .map(|item| {
            let qty = item.quantity.unwrap_or(1.0);
            let unit_price = item.unit_price.unwrap_or(0.0);
            item.amount.unwrap_or(qty * unit_price)
        })
        .sum();

    let subtotal = req.subtotal.unwrap_or(computed_subtotal);

    let discount_val = req.discount.unwrap_or_else(|| {
        req.discount_percent
            .map(|pct| subtotal * pct / 100.0)
            .unwrap_or(0.0)
    });

    let taxable_base = (subtotal - discount_val).max(0.0);
    let tax_val = req.tax_amount.unwrap_or_else(|| {
        req.tax_rate
            .map(|rate| taxable_base * rate / 100.0)
            .unwrap_or(0.0)
    });

    let shipping_val = req.shipping.unwrap_or(0.0);
    let total_val = req
        .total
        .unwrap_or(taxable_base + tax_val + shipping_val);
    let paid_val = req.amount_paid.unwrap_or(0.0);
    let balance_due = total_val - paid_val;

    let mut rows: Vec<(String, String)> = Vec::new();
    rows.push(("Subtotal".to_string(), format_money(subtotal, currency)));

    if discount_val.abs() > 1e-6 {
        let label = match req.discount_percent {
            Some(pct) if req.discount.is_none() => format!("Discount ({}%)", format_quantity(pct)),
            _ => "Discount".to_string(),
        };
        rows.push((label, format!("-{}", format_money(discount_val, currency))));
    }

    if tax_val.abs() > 1e-6 || req.tax_rate.is_some() {
        let base_label = req
            .tax_label
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("Tax");
        let label = match req.tax_rate {
            Some(rate) => format!("{} ({}%)", base_label, format_quantity(rate)),
            None => base_label.to_string(),
        };
        rows.push((label, format_money(tax_val, currency)));
    }

    if shipping_val.abs() > 1e-6 {
        rows.push(("Shipping".to_string(), format_money(shipping_val, currency)));
    }

    if paid_val.abs() > 1e-6 {
        rows.push((
            "Total".to_string(),
            format_money(total_val, currency),
        ));
        rows.push((
            "Amount Paid".to_string(),
            format!("-{}", format_money(paid_val, currency)),
        ));
    }

    let needed = rows.len() as f32 * 5.2 + 12.0;
    builder.ensure_space(needed);

    let box_x = CONTENT_RIGHT_MM - 76.0;
    let label_x = box_x + 3.0;
    let val_x = CONTENT_RIGHT_MM - 3.0;

    for (label, value) in &rows {
        builder.draw_text(label, label_x, builder.y, 9.0, false, color_muted());
        builder.draw_text_right(value, val_x, builder.y, 9.0, false, color_charcoal());
        builder.y -= 5.2;
    }

    let highlight_label = if paid_val.abs() > 1e-6 {
        "BALANCE DUE"
    } else {
        "TOTAL"
    };
    let highlight_val = if paid_val.abs() > 1e-6 {
        format_money(balance_due, currency)
    } else {
        format_money(total_val, currency)
    };

    let bar_h = 8.0;
    let bar_y = builder.y - bar_h + 2.5;
    builder.fill_rect(box_x, bar_y, 76.0, bar_h, color_navy());
    builder.draw_text(
        highlight_label,
        label_x,
        bar_y + 2.5,
        10.0,
        true,
        color_white(),
    );
    builder.draw_text_right(
        &highlight_val,
        val_x,
        bar_y + 2.5,
        10.5,
        true,
        color_white(),
    );

    builder.y = bar_y - 8.0;
}

fn render_text_section(builder: &mut PdfBuilder, heading: &str, body: &str) {
    builder.ensure_space(12.0);
    builder.draw_text(heading, MARGIN_LEFT_MM, builder.y, 8.0, true, color_accent());
    builder.y -= 4.5;

    let lines = wrap_text_to_width(body, CONTENT_WIDTH_MM, 9.0, false);
    for line in lines {
        builder.ensure_space(4.3);
        if !line.is_empty() {
            builder.draw_text(&line, MARGIN_LEFT_MM, builder.y, 9.0, false, color_charcoal());
        }
        builder.y -= 4.2;
    }
    builder.y -= 4.5;
}

fn format_quantity(qty: f64) -> String {
    if (qty - qty.round()).abs() < 1e-6 {
        format!("{}", qty.round() as i64)
    } else {
        let s = format!("{:.4}", qty);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn format_money(amount: f64, currency: &str) -> String {
    let negative = amount < -1e-9;
    let abs = amount.abs();
    let cents_total = (abs * 100.0).round() as i64;
    let whole = cents_total / 100;
    let cents = cents_total % 100;

    let whole_str = whole.to_string();
    let mut with_commas = String::with_capacity(whole_str.len() + whole_str.len() / 3);
    for (i, ch) in whole_str.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let formatted_whole: String = with_commas.chars().rev().collect();
    let prefix = if negative { "-" } else { "" };
    format!("{}{}{}.{:02}", prefix, currency, formatted_whole, cents)
}

// Wraps text to fit within `max_width_mm` while preserving explicit line breaks
// and leading indentation.
fn wrap_text_to_width(text: &str, max_width_mm: f32, size_pt: f32, bold: bool) -> Vec<String> {
    let mut result = Vec::new();
    for raw_line in text.lines() {
        let safe_line = sanitize_text(raw_line);
        if safe_line.trim().is_empty() {
            result.push(String::new());
            continue;
        }

        let leading_spaces: String = safe_line
            .chars()
            .take_while(|c| *c == ' ')
            .collect();
        let trimmed = safe_line.trim_start();
        let mut current = leading_spaces.clone();

        for word in trimmed.split_whitespace() {
            let candidate = if current.len() == leading_spaces.len() {
                format!("{}{}", current, word)
            } else {
                format!("{} {}", current, word)
            };

            if text_width_mm(&candidate, size_pt, bold) <= max_width_mm {
                current = candidate;
            } else {
                if current.len() > leading_spaces.len() {
                    result.push(current);
                    current = leading_spaces.clone();
                }

                // If a single word is wider than max_width_mm, split it by character
                if text_width_mm(&format!("{}{}", leading_spaces, word), size_pt, bold)
                    > max_width_mm
                {
                    let mut chunk = leading_spaces.clone();
                    for ch in word.chars() {
                        let mut next = chunk.clone();
                        next.push(ch);
                        if text_width_mm(&next, size_pt, bold) > max_width_mm
                            && chunk.len() > leading_spaces.len()
                        {
                            result.push(chunk);
                            chunk = leading_spaces.clone();
                        }
                        chunk.push(ch);
                    }
                    current = chunk;
                } else {
                    current.push_str(word);
                }
            }
        }

        if current.len() > leading_spaces.len() {
            result.push(current);
        }
    }
    result
}

fn sanitize_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\t' => out.push_str("    "),
            '\u{00A0}' => out.push(' '),
            '\u{2713}' | '\u{2714}' => out.push('*'),
            '\u{2192}' => out.push_str("->"),
            '\u{2190}' => out.push_str("<-"),
            '\u{2264}' => out.push_str("<="),
            '\u{2265}' => out.push_str(">="),
            '\r' => {}
            c if supports_helvetica(c) => out.push(c),
            _ => out.push('?'),
        }
    }
    out
}

fn text_width_mm(text: &str, size_pt: f32, bold: bool) -> f32 {
    let units: f32 = text.chars().map(|c| char_width_1000(c, bold)).sum();
    (units / 1000.0) * size_pt * PT_TO_MM
}

// Approximate glyph advance width in 1/1000 em for PDF built-in Helvetica / Helvetica-Bold.
fn char_width_1000(ch: char, bold: bool) -> f32 {
    let base = match ch {
        ' ' => 278.0,
        '!' | 'i' | 'l' | '|' | '.' | ',' | ':' | ';' | '\'' => 278.0,
        'I' | 'j' | 't' | 'f' | 'r' | '(' | ')' | '[' | ']' | '-' | '`' => 333.0,
        '"' | '/' | '\\' => 355.0,
        'c' | 'k' | 's' | 'v' | 'x' | 'y' | 'z' | 'J' => 500.0,
        'a' | 'b' | 'd' | 'e' | 'g' | 'h' | 'n' | 'o' | 'p' | 'q' | 'u' | '0'..='9' | '$'
        | '?' | '*' | '+' | '=' | '_' | '€' | '£' | '¥' => 556.0,
        'F' | 'L' | 'E' | 'B' | 'C' | 'K' | 'P' | 'R' | 'S' | 'T' | 'Z' | 'A' | 'V' | 'X'
        | 'Y' | '&' => 667.0,
        'D' | 'G' | 'H' | 'N' | 'U' | 'O' | 'Q' => 722.0,
        'M' | 'W' | 'm' | 'w' | '@' | '%' | '#' => 833.0,
        _ => 556.0,
    };
    if bold {
        base * 1.06
    } else {
        base
    }
}

// The built-in Helvetica font covers ASCII and the common Windows-1252 set.
fn supports_helvetica(character: char) -> bool {
    character.is_ascii()
        || ('\u{00A0}'..='\u{00FF}').contains(&character)
        || matches!(
            character,
            '€' | '‚' | 'ƒ' | '„' | '…' | '†' | '‡' | 'ˆ' | '‰' | 'Š' | '‹' | 'Œ' | 'Ž'
                | '‘' | '’' | '“' | '”' | '•' | '–' | '—' | '˜' | '™' | 'š' | '›' | 'œ'
                | 'ž' | 'Ÿ'
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::endpoints::invoices::PartyDetails;

    #[test]
    fn generates_pdf_for_legacy_text_only_request() {
        let req = CreateInvoiceRequest {
            text: Some("Invoice for Acme Ltd.\nConsulting: $500".to_string()),
            ..Default::default()
        };
        let bytes = create_invoice_pdf(&req);
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 500);
    }

    #[test]
    fn generates_multipage_pdf_for_long_text_and_many_items() {
        let long_text = (1..=120)
            .map(|i| format!("Line {}: Detailed consulting notes and deliverables covering architecture, implementation, and review.", i))
            .collect::<Vec<_>>()
            .join("\n");

        let items = (1..=45)
            .map(|i| LineItem {
                description: format!("Service Deliverable #{}", i),
                details: Some("Includes design, implementation, and verification".to_string()),
                quantity: Some(2.0),
                unit: Some("hrs".to_string()),
                unit_price: Some(150.0),
                amount: None,
            })
            .collect();

        let req = CreateInvoiceRequest {
            invoice_number: Some("INV-2026-0099".to_string()),
            issue_date: Some("2026-12-04".to_string()),
            due_date: Some("2026-12-18".to_string()),
            status: Some("DUE".to_string()),
            from: Some(PartyInput::Details(PartyDetails {
                name: Some("Northstar Studio LLC".to_string()),
                address: Some("410 Market St\nSan Francisco, CA 94105".to_string()),
                email: Some("billing@northstar.example".to_string()),
                ..Default::default()
            })),
            bill_to: Some(PartyInput::Text("Acme Ltd.\n742 Evergreen Terrace".to_string())),
            text: Some(long_text),
            items,
            tax_rate: Some(8.25),
            discount: Some(100.0),
            shipping: Some(25.0),
            amount_paid: Some(500.0),
            payment_terms: Some("Net 14".to_string()),
            payment_instructions: Some("ACH Routing: 121000358\nAccount: 0019283746".to_string()),
            notes: Some("Thank you for your business!".to_string()),
            terms: Some("Late payments are subject to a 1.5% monthly fee.".to_string()),
            footer: Some("Northstar Studio LLC - Confidential".to_string()),
            ..Default::default()
        };

        let bytes = create_invoice_pdf(&req);
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 2000);
    }

    #[test]
    fn formats_money_with_commas_and_signs() {
        assert_eq!(format_money(1250.5, "$"), "$1,250.50");
        assert_eq!(format_money(-42.1, "$"), "-$42.10");
        assert_eq!(format_money(0.0, "€"), "€0.00");
    }

    #[test]
    fn wraps_long_lines_by_width() {
        let text = "This is a moderately long line that should wrap cleanly into multiple lines when constrained to a narrow column width.";
        let wrapped = wrap_text_to_width(text, 60.0, 9.5, false);
        assert!(wrapped.len() >= 2);
        for line in wrapped {
            assert!(text_width_mm(&line, 9.5, false) <= 60.5);
        }
    }
}
