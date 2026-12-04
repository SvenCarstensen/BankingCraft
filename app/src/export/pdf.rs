//! Offline PDF export with selectable text, font fallback and paginated rows.
use super::Vault;
use crate::{categorize::categorize, ui::Model, view, AppState};
use chrono::Local;
use krilla::{
    color::rgb,
    geom::{PathBuilder, Point},
    metadata::Metadata,
    page::PageSettings,
    paint::Fill,
    text::{Font, GlyphId, KrillaGlyph, Tag},
    Document,
};
use parley::{
    Alignment, FontContext, FontFamily, FontWeight, LayoutContext, LineHeight, OverflowWrap,
    StyleProperty,
};
use rust_decimal::Decimal;
use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::Arc,
};

const WIDTH: f32 = 595.28;
const HEIGHT: f32 = 841.89;
const MARGIN: f32 = 36.;
const BOTTOM: f32 = HEIGHT - 48.;
const BODY: f32 = WIDTH - 2. * MARGIN;
const COL_X: [f32; 3] = [MARGIN, MARGIN + 78., WIDTH - MARGIN - 104.];
const COL_W: [f32; 3] = [68., BODY - 202., 104.];
const INK: [u8; 3] = [27, 40, 56];
const MUTED: [u8; 3] = [86, 100, 116];
const BLUE: [u8; 3] = [40, 89, 153];

pub(crate) struct PdfSelection {
    account: String,
    period: String,
    search: String,
    category: String,
}

impl PdfSelection {
    pub(crate) fn from_view(st: &AppState, vault: &Vault) -> Self {
        let period = match view::transaction_date_bounds(
            st.get_tx_period(),
            Local::now().date_naive(),
            &st.get_tx_date_from(),
            &st.get_tx_date_to(),
        ) {
            Ok((Some(from), Some(to))) => {
                format!("{} - {}", view::fmt_date(from), view::fmt_date(to))
            }
            Ok((Some(from), None)) => i18n::tr_format!("Ab {}", view::fmt_date(from)),
            _ => i18n::tr("Alle").into(),
        };
        Self {
            account: st
                .get_account_names()
                .row_data(st.get_tx_account().max(0) as usize)
                .unwrap_or_else(|| i18n::tr("Alle Konten").into()),
            period,
            search: st.get_tx_search(),
            category: if st.get_tx_category().is_empty() {
                i18n::tr("Alle Kategorien").into()
            } else {
                vault.category_label(&st.get_tx_category()).into()
            },
        }
    }
}

pub(crate) fn pdf(
    vault: &Vault,
    indices: &[usize],
    selection: &PdfSelection,
    path: &Path,
) -> Result<(), String> {
    let bytes = content(vault, indices, selection)?;
    // Render first, then replace atomically so a failed export preserves an existing PDF.
    crate::private_file::replace(path, &bytes).map_err(|error| error.to_string())
}

struct TextRun {
    font: Font,
    glyphs: Vec<KrillaGlyph>,
    size: f32,
    x: f32,
}

struct TextLine {
    text: Arc<str>,
    runs: Vec<TextRun>,
    height: f32,
    baseline: f32,
    color: [u8; 3],
}

enum Paint {
    Text { line: TextLine, x: f32, y: f32 },
    Rule { y: f32 },
}

type FontKey = (u64, u32, Vec<i16>);

struct Report {
    fonts: FontContext,
    layout: LayoutContext<()>,
    pdf_fonts: HashMap<FontKey, Font>,
    pages: Vec<Vec<Paint>>,
    y: f32,
    in_table: bool,
}

impl Report {
    fn new() -> Result<Self, String> {
        let mut fonts = FontContext::new();
        // The app's bundled font also permits export on systems without a sans-serif font.
        let defaults = egui::FontDefinitions::default();
        for data in defaults.font_data.values() {
            fonts
                .collection
                .register_fonts(parley::fontique::Blob::from(data.font.to_vec()), None);
        }
        let mut report = Self {
            fonts,
            layout: LayoutContext::new(),
            pdf_fonts: HashMap::new(),
            pages: Vec::new(),
            y: MARGIN,
            in_table: false,
        };
        report.new_page()?;
        Ok(report)
    }

    fn lines(
        &mut self,
        text: &str,
        width: f32,
        size: f32,
        bold: bool,
        right: bool,
        color: [u8; 3],
    ) -> Result<Vec<TextLine>, String> {
        // Treat bank-provided strings as text, never PDF instructions or markup.
        let text: Arc<str> = text
            .chars()
            .map(|c| if c.is_control() && c != '\n' { ' ' } else { c })
            .collect::<String>()
            .into();
        let mut builder = self
            .layout
            .ranged_builder(&mut self.fonts, &text, 1., false);
        builder.push_default(StyleProperty::FontFamily(FontFamily::Source(
            "Arial, Helvetica, 'Segoe UI', 'Noto Sans', Ubuntu, sans-serif".into(),
        )));
        builder.push_default(StyleProperty::FontSize(size));
        builder.push_default(StyleProperty::FontWeight(FontWeight::new(if bold {
            700.
        } else {
            400.
        })));
        builder.push_default(StyleProperty::LineHeight(LineHeight::FontSizeRelative(
            1.35,
        )));
        builder.push_default(StyleProperty::OverflowWrap(OverflowWrap::Anywhere));
        let mut layout = builder.build(&text);
        layout.break_all_lines(Some(width));
        layout.align(
            if right {
                Alignment::End
            } else {
                Alignment::Start
            },
            Default::default(),
        );
        let mut lines = Vec::new();
        for line in layout.lines() {
            let metrics = line.metrics();
            let mut x = metrics.offset;
            let mut runs = Vec::new();
            for run in line.runs() {
                let font_data = run.font();
                let key = (
                    font_data.data.id(),
                    font_data.index,
                    run.normalized_coords().to_vec(),
                );
                let font = if let Some(font) = self.pdf_fonts.get(&key) {
                    font.clone()
                } else {
                    let synthesis = run.synthesis();
                    let mut variations: Vec<_> = synthesis
                        .variation_settings()
                        .iter()
                        .map(|(tag, value)| (Tag::new(&tag.to_be_bytes()), *value))
                        .collect();
                    variations.push((Tag::new(b"opsz"), size));
                    let font = Font::new_variable(
                        font_data.data.as_ref().to_vec().into(),
                        font_data.index,
                        &variations,
                    )
                    .ok_or_else(|| {
                        i18n::tr("Die Schrift für den PDF-Export konnte nicht geladen werden.")
                            .to_string()
                    })?;
                    self.pdf_fonts.insert(key, font.clone());
                    font
                };
                let mut glyphs: Vec<KrillaGlyph> = Vec::new();
                for cluster in run.visual_clusters() {
                    if cluster.is_ligature_continuation() {
                        if let Some(glyph) = glyphs.last_mut() {
                            glyph.text_range.end = cluster.text_range().end;
                        }
                        continue;
                    }
                    for glyph in cluster.glyphs() {
                        if glyph.id == 0 {
                            return Err(i18n::tr(
                                "Für ein Zeichen im PDF-Export fehlt eine passende Schrift.",
                            )
                            .into());
                        }
                        glyphs.push(KrillaGlyph::new(
                            GlyphId::new(glyph.id),
                            glyph.advance / size,
                            glyph.x / size,
                            glyph.y / size,
                            0.,
                            cluster.text_range(),
                            None,
                        ));
                    }
                }
                runs.push(TextRun {
                    font,
                    glyphs,
                    size,
                    x,
                });
                x += run.advance();
            }
            lines.push(TextLine {
                text: text.clone(),
                runs,
                height: metrics.line_height,
                baseline: metrics.baseline - metrics.block_min_coord,
                color,
            });
        }
        Ok(lines)
    }

    fn place(&mut self, line: TextLine, x: f32, y: f32) {
        self.pages
            .last_mut()
            .unwrap()
            .push(Paint::Text { line, x, y });
    }

    fn new_page(&mut self) -> Result<(), String> {
        self.pages.push(Vec::new());
        self.y = MARGIN;
        for (text, size, color) in [("BankingCraft", 9., BLUE), (i18n::tr("Umsätze"), 22., INK)] {
            for line in self.lines(text, BODY, size, true, false, color)? {
                let height = line.height;
                self.place(line, MARGIN, self.y);
                self.y += height;
            }
        }
        self.y += 8.;
        if self.in_table {
            self.table_header()?;
        }
        Ok(())
    }

    fn paragraph(
        &mut self,
        text: &str,
        size: f32,
        bold: bool,
        color: [u8; 3],
    ) -> Result<(), String> {
        for line in self.lines(text, BODY, size, bold, false, color)? {
            if self.y + line.height > BOTTOM {
                self.new_page()?;
            }
            let height = line.height;
            self.place(line, MARGIN, self.y);
            self.y += height;
        }
        self.y += 4.;
        Ok(())
    }

    fn table_header(&mut self) -> Result<(), String> {
        let mut height = 0f32;
        for (col, label) in ["Buchungstag", "Name / Verwendungszweck", "Betrag"]
            .iter()
            .enumerate()
        {
            let mut y = self.y;
            for line in self.lines(i18n::tr(label), COL_W[col], 8.5, true, col == 2, MUTED)? {
                let h = line.height;
                self.place(line, COL_X[col], y);
                y += h;
            }
            height = height.max(y - self.y);
        }
        self.y += height + 5.;
        self.pages
            .last_mut()
            .unwrap()
            .push(Paint::Rule { y: self.y });
        self.y += 9.;
        Ok(())
    }

    fn row(&mut self, columns: [Vec<TextLine>; 3]) -> Result<(), String> {
        let height = columns
            .iter()
            .map(|lines| lines.iter().map(|line| line.height).sum::<f32>())
            .fold(0., f32::max);
        // Keep ordinary transactions together; unusually long purposes continue on the next page.
        if self.y + height + 12. > BOTTOM && height < BOTTOM - 140. && self.y > 140. {
            self.new_page()?;
        }
        let mut iterators = columns.map(|lines| lines.into_iter().peekable());
        let mut continued = false;
        while iterators.iter_mut().any(|lines| lines.peek().is_some()) {
            let top = self.y;
            let available = BOTTOM - top - 12.;
            let mut consumed = 0f32;
            for (col, lines) in iterators.iter_mut().enumerate() {
                let mut height = 0.;
                while lines
                    .peek()
                    .is_some_and(|line| height + line.height <= available)
                {
                    let line = lines.next().unwrap();
                    let h = line.height;
                    self.place(line, COL_X[col], top + height);
                    height += h;
                }
                consumed = consumed.max(height);
            }
            if consumed > 0. {
                continued = true;
                self.y += consumed + 6.;
                self.pages
                    .last_mut()
                    .unwrap()
                    .push(Paint::Rule { y: self.y });
                self.y += 7.;
            }
            if iterators.iter_mut().any(|lines| lines.peek().is_some()) {
                self.new_page()?;
                if continued {
                    self.paragraph(i18n::tr("Fortsetzung des Umsatzes"), 8., false, MUTED)?;
                }
            }
        }
        Ok(())
    }

    fn finish(mut self) -> Result<Vec<u8>, String> {
        let total = self.pages.len();
        for page in 0..total {
            let text = i18n::tr_format!("Seite {} von {}", page + 1, total);
            for line in self.lines(&text, BODY, 8., false, true, MUTED)? {
                self.pages[page].push(Paint::Text {
                    line,
                    x: MARGIN,
                    y: HEIGHT - 30.,
                });
            }
        }
        let mut document = Document::new();
        document
            .set_metadata(Metadata::new().title(format!("BankingCraft - {}", i18n::tr("Umsätze"))));
        for items in self.pages {
            let mut page = document.start_page_with(PageSettings::from_wh(WIDTH, HEIGHT).unwrap());
            let mut surface = page.surface();
            for item in items {
                match item {
                    Paint::Text { line, x, y } => {
                        let [r, g, b] = line.color;
                        surface.set_fill(Some(Fill {
                            paint: rgb::Color::new(r, g, b).into(),
                            ..Default::default()
                        }));
                        for run in line.runs {
                            surface.draw_glyphs(
                                Point::from_xy(x + run.x, y + line.baseline),
                                &run.glyphs,
                                run.font,
                                &line.text,
                                run.size,
                                false,
                            );
                        }
                    }
                    Paint::Rule { y } => {
                        surface.set_fill(Some(Fill {
                            paint: rgb::Color::new(220, 226, 233).into(),
                            ..Default::default()
                        }));
                        let mut path = PathBuilder::new();
                        path.move_to(MARGIN, y);
                        path.line_to(WIDTH - MARGIN, y);
                        path.line_to(WIDTH - MARGIN, y + 0.5);
                        path.line_to(MARGIN, y + 0.5);
                        path.close();
                        surface.draw_path(&path.finish().unwrap());
                    }
                }
            }
            surface.finish();
            page.finish();
        }
        document
            .finish()
            .map_err(|_| i18n::tr("Der PDF-Export konnte nicht erstellt werden.").into())
    }
}

fn content(vault: &Vault, indices: &[usize], selection: &PdfSelection) -> Result<Vec<u8>, String> {
    if indices.is_empty() {
        return Err(i18n::tr("Keine Umsätze für diese Auswahl.").into());
    }
    let transactions = indices
        .iter()
        .map(|&index| {
            vault
                .transactions
                .get(index)
                .ok_or_else(|| i18n::tr("Umsatz nicht gefunden").to_string())
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut report = Report::new()?;
    report.paragraph(
        &i18n::tr_format!("Erstellt am {}", Local::now().format("%d.%m.%Y %H:%M")),
        8.5,
        false,
        MUTED,
    )?;
    for (label, value) in [
        ("Konto", &selection.account),
        ("Zeitraum", &selection.period),
        ("Kategorie", &selection.category),
        ("Suche", &selection.search),
    ] {
        if !value.is_empty() {
            report.paragraph(&format!("{}: {}", i18n::tr(label), value), 9., false, INK)?;
        }
    }
    let mut sums = BTreeMap::<String, (Decimal, Decimal)>::new();
    for t in &transactions {
        if t.tx.pending {
            continue;
        }
        let currency = if t.tx.currency.is_empty() {
            "EUR"
        } else {
            &t.tx.currency
        };
        let sum = sums.entry(currency.into()).or_default();
        if t.tx.amount.is_sign_negative() {
            sum.1 -= t.tx.amount;
        } else {
            sum.0 += t.tx.amount;
        }
    }
    let totals = |expenses: bool| {
        if sums.is_empty() {
            view::fmt_eur(Decimal::ZERO)
        } else {
            sums.iter()
                .map(|(currency, sum)| {
                    view::fmt_money(if expenses { sum.1 } else { sum.0 }, currency)
                })
                .collect::<Vec<_>>()
                .join(" / ")
        }
    };
    report.y += 5.;
    report.paragraph(
        &i18n::tr_format!(
            "{} Umsätze · Einnahmen {} · Ausgaben {}",
            transactions.len(),
            totals(false),
            totals(true)
        ),
        10.,
        true,
        INK,
    )?;
    if transactions.iter().any(|t| t.tx.pending) {
        report.paragraph(
            i18n::tr("Vorgemerkte Umsätze sind nicht in Einnahmen und Ausgaben enthalten."),
            8.,
            false,
            MUTED,
        )?;
    }
    report.y += 9.;
    report.in_table = true;
    if report.y + 70. > BOTTOM {
        report.new_page()?;
    } else {
        report.table_header()?;
    }
    for stored in transactions {
        let tx = &stored.tx;
        let date = if tx.date_unknown {
            i18n::tr("Buchungsdatum nicht geliefert").into()
        } else {
            view::fmt_date(tx.booking_date)
        };
        let mut dates = report.lines(&date, COL_W[0], 9., false, false, INK)?;
        if !tx.date_unknown && tx.value_date != tx.booking_date {
            dates.extend(report.lines(
                &format!("{}\n{}", i18n::tr("Valuta"), view::fmt_date(tx.value_date)),
                COL_W[0],
                8.,
                false,
                false,
                MUTED,
            )?);
        }
        let name = if tx.counterparty_name.is_empty() {
            if tx.posting_text.is_empty() {
                i18n::tr("Umsatz")
            } else {
                &tx.posting_text
            }
        } else {
            &tx.counterparty_name
        };
        let mut details = report.lines(name, COL_W[1], 10., true, false, INK)?;
        details.extend(report.lines(
            &view::account_label(vault, stored.account_id),
            COL_W[1],
            8.,
            false,
            false,
            MUTED,
        )?);
        for (index, text) in [&tx.purpose, &tx.posting_text].into_iter().enumerate() {
            if !text.is_empty() && text.as_str() != name && (index == 0 || text != &tx.purpose) {
                details.extend(report.lines(text, COL_W[1], 9., false, false, INK)?);
            }
        }
        if !tx.counterparty_iban.is_empty() {
            details.extend(report.lines(
                &format!("IBAN: {}", tx.counterparty_iban),
                COL_W[1],
                8.,
                false,
                false,
                MUTED,
            )?);
        }
        details.extend(report.lines(
            &format!(
                "{}: {}",
                i18n::tr("Kategorie"),
                vault.category_label(&categorize(stored, vault))
            ),
            COL_W[1],
            8.,
            false,
            false,
            MUTED,
        )?);
        let mut amount = report.lines(
            &view::fmt_money(tx.amount, &tx.currency),
            COL_W[2],
            10.,
            true,
            true,
            INK,
        )?;
        amount.extend(report.lines(
            i18n::tr(if tx.pending { "vorgemerkt" } else { "gebucht" }),
            COL_W[2],
            8.,
            false,
            true,
            MUTED,
        )?);
        report.row([dates, details, amount])?;
    }
    report.finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn pdf_export_renders_visible_order_unicode_and_multipage_purposes() {
        i18n::with_language(i18n::Language::German, || {
            let app = crate::AppWindow::new().unwrap();
            let st = app.global::<AppState>();
            let mut vault = Vault::default();
            let account = vault.merge_accounts(
                1,
                vec![banking::Account {
                    product: "Geschäftskonto Müller & Söhne".into(),
                    account_number: "123456".into(),
                    ..Default::default()
                }],
            )[0];
            for i in 0..18 {
                let mut tx = crate::business_tests::tx(
                    if i == 0 { 125050 } else { -12345 - i },
                    "2026-11-30",
                );
                tx.counterparty_name = format!("Beleg {i:02} · Müller, François & Großhandel");
                tx.purpose = format!("Rechnung {i:02} für Bürobedarf und Zubehör.\nReferenz: ÄÖÜäöüß € <PDF> (Text) \\ unverändert.");
                tx.counterparty_iban = "DE02120300000000202051".into();
                if i == 1 {
                    tx.pending = true;
                    tx.date_unknown = true;
                }
                if i == 2 {
                    tx.currency = "USD".into();
                }
                if i == 3 {
                    tx.purpose = format!(
                        "{}\nENDE-LANGER-VERWENDUNGSZWECK",
                        "Langer Verwendungszweck mit vollständigem Text. ".repeat(220)
                    );
                }
                if i == 4 {
                    tx.purpose = format!("REFERENZ-{}-ENDE", "1234567890".repeat(60));
                }
                vault.transactions.push(crate::store::StoredTx {
                    account_id: account,
                    tx,
                    category: None,
                });
            }
            st.set_tx_period(6);
            st.set_tx_date_from("01.11.2026".into());
            st.set_tx_date_to("30.11.2026".into());
            st.set_tx_search("Müller".into());
            let selection = PdfSelection::from_view(&st, &vault);
            assert!(content(&vault, &[], &selection).is_err());
            assert!(content(&vault, &[999], &selection).is_err());
            // Deliberately omit one stored transaction and preserve a non-chronological UI order.
            let indices: Vec<_> = (0..17).rev().collect();
            let bytes = content(&vault, &indices, &selection).unwrap();
            assert!(bytes.starts_with(b"%PDF-"));

            let directory = std::env::temp_dir().join(format!(
                "bankingcraft-pdf-save-{:016x}",
                rand::random::<u64>()
            ));
            let folder = directory.join("Eigene Ablage");
            std::fs::create_dir_all(&folder).unwrap();
            let path = folder.join("Umsätze November 2026.pdf");
            pdf(&vault, &[0], &selection, &path).unwrap();
            assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-"));
            std::fs::write(&path, b"existing PDF").unwrap();
            assert!(pdf(&vault, &[999], &selection, &path).is_err());
            assert_eq!(std::fs::read(&path).unwrap(), b"existing PDF");
            pdf(&vault, &[0, 1, 2], &selection, &path).unwrap();
            assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF-"));
            assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1);
            std::fs::remove_dir_all(directory).unwrap();

            if let Some(directory) = std::env::var_os("BANKINGCRAFT_PDF_PREVIEW") {
                let directory = PathBuf::from(directory);
                std::fs::create_dir_all(&directory).unwrap();
                std::fs::write(directory.join("transactions-multipage.pdf"), &bytes).unwrap();
                std::fs::write(
                    directory.join("transactions-single.pdf"),
                    content(&vault, &[0, 1, 2], &selection).unwrap(),
                )
                .unwrap();
                i18n::with_language(i18n::Language::French, || {
                    std::fs::write(
                        directory.join("transactions-fr.pdf"),
                        content(&vault, &[0, 1, 2], &selection).unwrap(),
                    )
                    .unwrap();
                });
            }
        });
    }
}
