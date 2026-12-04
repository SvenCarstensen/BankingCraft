//! Headless interaction and rendering tests. Never opens a real vault or bank connection.
use super::{render::Desktop, AppWindow};
pub fn harness(
    app: &AppWindow,
    width: f32,
    height: f32,
) -> egui_kittest::Harness<'static, Desktop> {
    let app = app.clone();
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(width, height))
        .build_eframe(move |cc| Desktop::new(app, &cc.egui_ctx));
    harness.run_steps(4);
    harness
}
pub fn snapshot(app: &AppWindow, width: u32, height: u32, path: impl AsRef<std::path::Path>) {
    let mut harness = harness(app, width as f32, height as f32);
    harness
        .render()
        .expect("offscreen renderer")
        .save(path)
        .unwrap();
}

#[test]
fn account_refresh_dialog_shows_distinct_accounts_and_fits_the_window() {
    use super::state::{RefreshAccountRow, RefreshStatus};
    use egui_kittest::kittest::Queryable;
    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap();
        let st = app.global::<crate::AppState>();
        st.set_unlocked(true);
        st.set_page(1);
        let mut vault = crate::store::Vault::default();
        crate::demo::add_demo(&mut vault);
        crate::view::refresh_all(&app, &vault, &mut Default::default());
        st.set_busy(true);
        let title = "Tagesgeld · Testbank: Umsätze abrufen …";
        st.set_busy_text(title.into());
        let names = ["Privates Girokonto", "Tagesgeld", "Gemeinschaftskonto für laufende Haushaltsausgaben"];
        st.set_busy_accounts(names.iter().enumerate().map(|(i, name)| RefreshAccountRow {
            id: i as u32, name: name.to_string(),
            number: format!("DE00 0000 0000 0000 0000 0{i}"),
            status: [RefreshStatus::Done, RefreshStatus::Transactions, RefreshStatus::Waiting][i],
        }).collect());
        for (width, height, theme) in [(1100., 680., 2), (1360., 860., 1)] {
            st.set_theme_mode(theme);
            let mut harness = harness(&app, width, height);
            let mut bottom = harness.get_by_label(title).rect().bottom();
            for (i, (name, status)) in names.iter().zip(["Aktualisiert", "Umsätze abrufen …", "Wartet auf Abruf"]).enumerate() {
                let name_rect = harness.get_by_label(name).rect();
                let number = harness.get_by_label(&format!("DE00 0000 0000 0000 0000 0{i}")).rect();
                let status = harness.get_by_label(status).rect();
                assert!(name_rect.top() > bottom);
                assert!(number.top() >= name_rect.bottom() && status.top() >= number.bottom());
                assert!(name_rect.left() > 0. && name_rect.right() < width);
                bottom = status.bottom();
            }
            assert!(bottom < height - 24.);
            if let Some(path) = std::env::var_os("BANKINGCRAFT_REFRESH_PREVIEW") {
                let path = std::path::PathBuf::from(path);
                std::fs::create_dir_all(&path).unwrap();
                harness.render().unwrap().save(path.join(format!("refresh-{theme}.png"))).unwrap();
            }
        }
    });
}

#[test]
fn long_bank_error_details_copy_the_complete_message_and_close_with_the_toast() {
    use egui_kittest::kittest::Queryable;
    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap();
        let st = app.global::<crate::AppState>();
        st.set_unlocked(true);
        let message = format!("Testbank: Umsatzabruf fehlgeschlagen.\n{}\nHBCI: 9160 - Nicht belegt.\n(AqBanking-Status -1)",
            "Synthetischer Bankhinweis ohne Kontodaten.\n".repeat(30));
        crate::toast(&app, &message, true);
        let mut harness = harness(&app, 1100., 680.);
        let preview = message.lines().take(2).collect::<Vec<_>>().join("\n");
        assert!(harness.get_by_label("Details anzeigen").rect().top() >= harness.get_by_label(&preview).rect().bottom());
        harness.get_by_label("Details anzeigen").click();
        harness.run_steps(4);
        harness.get_by_label("Fehlermeldung kopieren").click();
        let mut copied = false;
        for _ in 0..4 {
            harness.step();
            copied |= harness.output().platform_output.commands.iter().any(|command|
                matches!(command, egui::OutputCommand::CopyText(text) if text == &message));
        }
        assert!(copied, "copy must include the offscreen error code and final status");
        if let Some(path) = std::env::var_os("BANKINGCRAFT_ERROR_PREVIEW") {
            harness.render().unwrap().save(path).unwrap();
        }
        st.set_toast(Default::default()); // dismissal / vault-lock cleanup
        harness.run_steps(3);
        assert!(harness.query_by_label("Fehlermeldung kopieren").is_none());
    });
}

#[test]
fn grouped_account_drag_scrolls_at_the_viewport_edge_and_can_be_cancelled() {
    use egui_kittest::kittest::Queryable;
    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap();
        let st = app.global::<crate::AppState>();
        st.set_unlocked(true); st.set_page(1);
        let mut vault = crate::store::Vault::default();
        vault.merge_accounts(1, (0..8).map(|i| banking::Account {
            account_number: i.to_string(), product: format!("Row {i}"), ..Default::default()
        }).collect());
        crate::view::refresh_all(&app, &vault, &mut Default::default());
        st.on_move_group_account(|_, _, _| panic!("Cancelled scrolling must not move an account"));
        let mut harness = harness(&app, 1100., 680.);
        let source = harness.get_by_label("Konto verschieben: Row 0").rect();
        harness.hover_at(source.center()); harness.drag_at(source.center()); harness.run_steps(2);
        harness.hover_at(egui::pos2(1000., 675.)); harness.run_steps(100);
        let row = harness.query_by_label("Konto verschieben: Row 0");
        assert!(row.is_none_or(|r| r.rect().top() < source.top() - 100.));
        harness.key_press(egui::Key::Escape); harness.run_steps(2);
        harness.drop_at(egui::pos2(1000., 400.)); harness.run_steps(3);
    });
}

#[test]
fn standing_schedule_controls_stay_aligned_at_both_desktop_widths_in_all_languages() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for language in [
        i18n::Language::German,
        i18n::Language::English,
        i18n::Language::French,
        i18n::Language::Spanish,
    ] {
        i18n::with_language(language, || {
            let app = AppWindow::new().unwrap();
            let st = app.global::<crate::AppState>();
            st.set_unlocked(true);
            st.set_page(4);
            for width in [1100., 1360.] {
                let harness = harness(&app, width, 860.);
                let edits: Vec<_> = harness
                    .query_all_by_role(Role::TextInput)
                    .map(|n| n.rect())
                    .collect();
                assert_eq!(edits.len(), 7);
                let combos: Vec<_> = harness
                    .query_all_by_role(Role::ComboBox)
                    .map(|n| n.rect())
                    .collect();
                assert_eq!(combos.len(), 2);
                let controls = [combos[1], edits[4], edits[5], edits[6]];
                for pair in controls.windows(2) {
                    assert!(
                        (pair[0].center().y - pair[1].center().y).abs() <= 1.,
                        "unaligned {language:?} {width}: {pair:?}"
                    );
                    assert!(
                        pair[0].right() + 10. <= pair[1].left(),
                        "overlap {language:?} {width}: {pair:?}"
                    );
                }
                assert!(controls[3].right() < width - 24.);
            }
        });
    }
}

#[test]
fn overview_dropdowns_dispatch_independently_and_filter_the_visible_models() {
    use super::Model;
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    use std::{cell::RefCell, rc::Rc};
    let app = AppWindow::new().unwrap();
    let st = app.global::<crate::AppState>();
    st.set_unlocked(true);
    let mut vault = crate::store::Vault::default();
    crate::demo::add_demo(&mut vault);
    let group = vault.create_group("Only savings").unwrap();
    vault
        .assign_group(vault.accounts[1].id, Some(group))
        .unwrap();
    let vault = Rc::new(vault);
    let state = Rc::new(RefCell::new(crate::view::ViewState::default()));
    crate::view::refresh_all(&app, &vault, &mut state.borrow_mut());
    let weak = app.as_weak();
    let v = vault.clone();
    let view = state.clone();
    st.on_overview_group_changed(move |tile, index| {
        crate::view::change_overview_group(&weak.unwrap(), &v, &mut view.borrow_mut(), tile, index)
    });
    let old_months = st.get_months();
    let old_categories = st.get_category_stats();
    let old_upcoming = st.get_upcoming();
    let mut harness = harness(&app, 1360., 1360.);
    let first = harness.query_all_by_role(Role::ComboBox).next().unwrap();
    first.click();
    harness.run_steps(3);
    harness
        .query_all_by_label("Only savings")
        .last()
        .unwrap()
        .click();
    harness.run_steps(3);
    assert_ne!(st.get_recent_group(), 0);
    assert!(st.get_recent().iter().all(|row| !row.negative));
    assert_eq!(st.get_months(), old_months);
    assert_eq!(st.get_category_stats(), old_categories);
    assert_eq!(st.get_upcoming(), old_upcoming);
    assert_eq!(
        (
            st.get_category_group(),
            st.get_months_group(),
            st.get_upcoming_group()
        ),
        (0, 0, 0)
    );
}

#[test]
fn overview_cards_share_row_heights_after_content_changes_and_resize() {
    use super::{theme::Theme, Model, ModelRc};
    use egui::{Rect, Shape};

    fn card_bounds(shape: &Shape, theme: &Theme, bounds: &mut Vec<Rect>) {
        match shape {
            Shape::Vec(shapes) => {
                for shape in shapes {
                    card_bounds(shape, theme, bounds);
                }
            }
            Shape::Rect(rect)
                if rect.fill == theme.card_bg
                    && rect.stroke.color == theme.card_border
                    && rect.rect.height() > 200. =>
            {
                bounds.push(rect.rect);
            }
            Shape::Mesh(mesh) => {
                // The large mesh is the total-balance gradient; icons are much smaller.
                let rect = mesh.vertices.iter().fold(Rect::NOTHING, |rect, vertex| {
                    rect.union(Rect::from_min_max(vertex.pos, vertex.pos))
                });
                if rect.width() > 200. && rect.height() > 200. {
                    bounds.push(rect);
                }
            }
            _ => {}
        }
    }

    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap();
        let st = app.global::<crate::AppState>();
        st.set_unlocked(true);
        st.set_theme_mode(2);
        let mut vault = crate::store::Vault::default();
        crate::demo::add_demo(&mut vault);
        crate::view::refresh_all(&app, &vault, &mut Default::default());
        let recent = st.get_recent();
        let categories = st.get_category_stats();
        let upcoming = st.get_upcoming();
        let mut harness = harness(&app, 1360., 1800.);
        let theme = Theme::new(true);
        for width in [1360., 1100., 1900.] {
            harness.set_size(egui::vec2(width, 1800.));
            let mut dense_height = 0.;
            for case in ["normal", "dense", "empty"] {
                st.set_recent(if case == "empty" {
                    Default::default()
                } else {
                    recent.clone()
                });
                st.set_category_stats(if case == "empty" {
                    Default::default()
                } else {
                    categories.clone()
                });
                st.set_upcoming(match case {
                    "empty" => Default::default(),
                    "dense" => ModelRc::new(
                        (0..12)
                            .map(|i| super::state::StandingRow {
                                name: format!("Demo-Dauerauftrag {i}"),
                                amount: "−10,00 €".into(),
                                ..upcoming.row_data(0).unwrap_or_default()
                            })
                            .collect(),
                    ),
                    _ => upcoming.clone(),
                });
                harness.run_steps(4);
                let mut bounds = Vec::new();
                for shape in &harness.output().shapes {
                    card_bounds(&shape.shape, &theme, &mut bounds);
                }
                bounds.sort_by(|a, b| {
                    a.top()
                        .total_cmp(&b.top())
                        .then(a.left().total_cmp(&b.left()))
                });
                assert_eq!(
                    bounds.len(),
                    6,
                    "all overview cards: {width} {case}: {bounds:?}"
                );
                for (row, pair) in bounds.as_chunks::<2>().0.iter().enumerate() {
                    assert!(
                        (pair[0].top() - pair[1].top()).abs() < 0.1,
                        "row {row}: {pair:?}"
                    );
                    assert!(
                        (pair[0].bottom() - pair[1].bottom()).abs() < 0.1,
                        "row {row}: {width} {case}: {pair:?}"
                    );
                    assert!(pair[0].right() < pair[1].left());
                    assert!(pair[1].right() <= width);
                    if row > 0 {
                        assert!(bounds[(row - 1) * 2].bottom() < pair[0].top());
                    }
                }
                if case == "dense" {
                    dense_height = bounds[4].height();
                }
                if case == "empty" {
                    assert!(
                        bounds[4].height() < dense_height,
                        "row must shrink when filtered"
                    );
                }
                if let Some(dir) = std::env::var_os("BANKINGCRAFT_LAYOUT_REVIEW") {
                    let dir = std::path::PathBuf::from(dir);
                    std::fs::create_dir_all(&dir).unwrap();
                    harness
                        .render()
                        .unwrap()
                        .save(dir.join(format!("overview-{width}-{case}.png")))
                        .unwrap();
                }
            }
        }
    });
}

#[test]
fn changing_vault_selection_wipes_password_drafts() {
    let app = AppWindow::new().unwrap();
    let st = app.global::<crate::AppState>();
    let mut harness = harness(&app, 1100., 680.);
    harness.state_mut().passwords = ["synthetic secret".into(), "repeated secret".into()];
    st.set_vault_selection_revision(st.get_vault_selection_revision() + 1);
    harness.run_steps(3);
    assert!(harness.state().passwords.iter().all(String::is_empty));
}

#[test]
fn long_account_names_do_not_expand_transaction_filter_controls() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable;
    for language in [
        i18n::Language::German,
        i18n::Language::English,
        i18n::Language::French,
        i18n::Language::Spanish,
    ] {
        i18n::with_language(language, || {
            let app = AppWindow::new().unwrap();
            let st = app.global::<crate::AppState>();
            st.set_unlocked(true);
            st.set_page(2);
            st.set_account_names(super::ModelRc::new(vec![
                "A very long account name with a long bank name".repeat(3),
            ]));
            for width in [1100., 1360.] {
                let harness = harness(&app, width, 860.);
                let account = harness
                    .query_all_by_role(Role::ComboBox)
                    .next()
                    .unwrap()
                    .rect();
                let search = harness
                    .query_all_by_role(Role::TextInput)
                    .next()
                    .unwrap()
                    .rect();
                assert!(account.right() + 10. <= search.left());
                assert!(search.right() < width - 20.);
                assert!((account.center().y - search.center().y).abs() <= 1.);
                let mut right = account.left();
                for label in ["Alle", "30 Tage", "90 Tage", "Letzter Monat", "Vorletzter Monat", "Dieses Jahr", "Eigener Zeitraum"] {
                    let period = harness.get_by_label(i18n::tr(label)).rect();
                    assert!(period.left() >= right && period.right() < width - 20., "{language:?} {width}: {period:?}");
                    assert!(period.top() > search.bottom());
                    right = period.right();
                }
            }
        });
    }
}

#[test]
fn transaction_period_controls_filter_rows_and_validate_date_edits() {
    use super::Model;
    use chrono::{Datelike, Duration, Local, Months};
    use egui::{accesskit::Role, Key};
    use egui_kittest::kittest::{By, Queryable};
    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap();
        let st = app.global::<crate::AppState>();
        st.set_unlocked(true);
        st.set_page(2);
        st.set_tx_account(1);
        st.set_tx_period(3);
        let today = Local::now().date_naive();
        let this_month = today.with_day(1).unwrap();
        let last_month = this_month - Months::new(1);
        let previous_month = this_month - Months::new(2);
        let mut vault = crate::store::Vault::default();
        let id = vault.merge_accounts(1, vec![banking::Account { product: "Testkonto".into(), ..Default::default() }])[0];
        vault.accounts[0].balance = Some(banking::Balance { booked: 100.into(), available: None, currency: "EUR".into(), date: today });
        for (i, date) in [previous_month, last_month - Duration::days(1), last_month, this_month - Duration::days(1), today].into_iter().enumerate() {
            let mut tx = crate::business_tests::tx(-100 * (i as i64 + 1), &date.to_string());
            tx.counterparty_name = format!("Testumsatz {}", i + 1);
            vault.merge_transactions(id, vec![tx]);
        }
        let mut vs = crate::view::ViewState::default();
        crate::view::refresh_all(&app, &vault, &mut vs);
        crate::view::show_detail(&app, &vault, 4);
        let weak = app.as_weak();
        st.on_tx_filter_changed(move || crate::view::refresh_transactions(&weak.unwrap(), &vault, &vs));
        let weak = app.as_weak();
        st.on_navigate(move |page| {
            let app = weak.unwrap();
            if page == 2 { crate::transactions_ui::open(&app); } else { app.global::<crate::AppState>().set_page(page); }
        });
        let indices = || st.get_tx_rows().iter().filter(|row| !row.is_header).map(|row| row.index).collect::<Vec<_>>();
        let mut harness = harness(&app, 1100., 860.);
        harness.get_by_label("Letzter Monat").click(); harness.run_steps(3);
        assert_eq!(indices(), [3, 2]);
        assert!(!st.get_tx_detail().valid);
        assert!(st.get_tx_summary().contains("Ausgaben 7,00 €"));
        assert!(st.get_tx_rows().iter().filter(|r| r.is_header).all(|r| r.day_balance.starts_with("Tagessumme")));
        harness.get_by_label("Vorletzter Monat").click(); harness.run_steps(3);
        assert_eq!(indices(), [1, 0]);
        harness.get_by_label("Eigener Zeitraum").click(); harness.run_steps(3);
        assert!(!st.get_tx_date_from().is_empty() && !st.get_tx_date_to().is_empty());
        st.set_tx_date_from(String::new()); st.set_tx_date_to(String::new());
        harness.run_steps(2);
        harness.get(By::new().role(Role::TextInput).label("Von")).click(); harness.run_steps(2);
        harness.get(By::new().role(Role::TextInput).label("Von")).type_text(&crate::view::fmt_date(last_month));
        harness.run_steps(3);
        assert!(indices().is_empty());
        harness.get(By::new().role(Role::TextInput).label("Bis einschließlich")).click(); harness.run_steps(2);
        harness.get(By::new().role(Role::TextInput).label("Bis einschließlich")).type_text(&crate::view::fmt_date(this_month - Duration::days(1)));
        harness.run_steps(3);
        assert_eq!(indices(), [3, 2]);
        harness.key_press(Key::Tab); harness.run_steps(2);
        if let Some(dir) = std::env::var_os("BANKINGCRAFT_PERIOD_PREVIEW") {
            let dir = std::path::PathBuf::from(dir);
            std::fs::create_dir_all(&dir).unwrap();
            harness.render().unwrap().save(dir.join("custom-period.png")).unwrap();
        }
        harness.get_by_label("Alle").click(); harness.run_steps(3);
        assert_eq!(indices(), [4, 3, 2, 1, 0]);
        assert!(harness.query(By::new().role(Role::TextInput).label("Von")).is_none());
        harness.get_by_label("Eigener Zeitraum").click(); harness.run_steps(3);
        assert_eq!(indices(), [3, 2], "custom dates survive preset changes");
        st.set_tx_date_to(String::new()); harness.run_steps(2);
        harness.get(By::new().role(Role::TextInput).label("Bis einschließlich")).click(); harness.run_steps(2);
        harness.get(By::new().role(Role::TextInput).label("Bis einschließlich")).type_text(&crate::view::fmt_date(last_month - Duration::days(1)));
        harness.run_steps(3);
        assert!(indices().is_empty());
        harness.get_by_label("Das Startdatum darf nicht nach dem Enddatum liegen.");
        harness.get_by_label("Letzter Monat").click(); harness.run_steps(3);
        assert_eq!(indices(), [3, 2], "invalid custom dates do not affect presets");
        harness.get(By::new().role(Role::ComboBox)).click(); harness.run_steps(2);
        harness.get_by_label(&st.get_account_names().row_data(0).unwrap()).click(); harness.run_steps(3);
        assert_eq!(st.get_tx_period(), 3, "changing the account resets the date filter");
        assert_eq!(indices(), [4, 3, 2, 1, 0]);
        harness.get_by_label("Letzter Monat").click(); harness.run_steps(3);
        assert_eq!(indices(), [3, 2]);
        st.invoke_navigate(1); harness.run_steps(3);
        st.invoke_navigate(2); harness.run_steps(3);
        assert_eq!(st.get_tx_period(), 3, "opening the page restores all transactions");
        assert_eq!(indices(), [4, 3, 2, 1, 0]);
    });
}

#[test]
fn pdf_export_button_uses_the_visible_rows_and_fits_the_transaction_toolbar() {
    use std::{cell::RefCell, rc::Rc};
    use egui_kittest::kittest::Queryable;
    for language in [i18n::Language::German, i18n::Language::English, i18n::Language::French, i18n::Language::Spanish] {
        i18n::with_language(language, || {
            let app = AppWindow::new().unwrap();
            let st = app.global::<crate::AppState>();
            st.set_unlocked(true); st.set_page(2);
            st.set_tx_summary("970 Umsätze · Einnahmen 95.628,85 € · Ausgaben 87.309,74 €".into());
            let calls = Rc::new(RefCell::new(Vec::new()));
            let captured = calls.clone(); let weak = app.as_weak();
            st.on_export_pdf(move || captured.borrow_mut().push(crate::visible_tx(&weak.unwrap())));
            for width in [1100., 1360.] {
                st.set_tx_rows(super::ModelRc::new(vec![
                    super::state::TxRow { is_header: true, ..Default::default() },
                    super::state::TxRow { index: 42, ..Default::default() },
                    super::state::TxRow { index: 7, ..Default::default() },
                ]));
                let mut h = harness(&app, width, 860.);
                let mut last_right = 0.;
                let summary = h.get_by_label(&st.get_tx_summary()).rect();
                assert!(summary.right() <= width - 20.);
                for label in ["PDF", "CSV", "camt.052", "Umsätze synchronisieren"] {
                    let rect = h.get_by_label(i18n::tr(label)).rect();
                    assert!(rect.left() >= 240. && rect.left() >= last_right && rect.right() <= width - 20., "{language:?} {width}: {rect:?}");
                    assert!(summary.top() >= rect.bottom(), "summary must remain below export actions");
                    last_right = rect.right();
                }
                h.get_by_label("PDF").click(); h.run_steps(3);
                assert_eq!(calls.borrow().last().unwrap(), &[42, 7]);
                let count = calls.borrow().len();
                st.set_tx_rows(Default::default()); h.run_steps(3);
                h.get_by_label("PDF").click(); h.run_steps(3);
                assert_eq!(calls.borrow().len(), count, "empty selection cannot be exported");
                if width == 1100. && language == i18n::Language::German {
                    if let Some(directory) = std::env::var_os("BANKINGCRAFT_PDF_PREVIEW") {
                        h.render().unwrap().save(std::path::PathBuf::from(directory).join("pdf-toolbar.png")).unwrap();
                    }
                }
            }
        });
    }
}

#[test]
fn tan_dialog_keeps_cancel_and_submission_visible_for_all_challenges() {
    use egui_kittest::kittest::Queryable;
    let app = AppWindow::new().unwrap();
    let st = app.global::<crate::AppState>();
    st.set_unlocked(true);
    st.set_show_tan(true);
    st.set_tan_title("Synthetic approval".into());
    st.set_tan_text("Synthetic bank instruction. ".repeat(120));
    st.set_tan_image(super::Image::from_rgba8(
        super::SharedPixelBuffer::clone_from_slice(&[255; 16], 2, 2),
    ));
    st.set_flicker_width(480.);
    let mut harness = harness(&app, 1100., 680.);
    for kind in 0..4 {
        st.set_tan_kind(kind);
        st.set_tan_usb_possible(kind == 1);
        harness.run_steps(4);
        for label in [
            i18n::tr("Abbrechen"),
            i18n::tr(if kind == 3 {
                "Freigabestatus prüfen"
            } else {
                "TAN senden"
            }),
        ] {
            let r = harness.get_by_label(label).rect();
            assert!(r.top() >= 20. && r.bottom() <= 660., "kind {kind}: {r:?}");
        }
    }
}

#[test]
fn automatic_approval_waits_then_closes_on_success_and_keeps_errors_visible() {
    use banking::Interaction;
    use egui_kittest::kittest::Queryable;
    use std::sync::{Arc,Mutex,atomic::{AtomicBool,Ordering}};
    i18n::with_language(i18n::Language::German, || {
        for outcome in 0..3 {
            let app=AppWindow::new().unwrap();
            let st=app.global::<crate::AppState>(); st.set_unlocked(true);
            let ctx=crate::jobs::Ctx { vault:Arc::new(Mutex::new(crate::store::Vault::default())),
                file:Arc::new(Mutex::new(None)), bridge:crate::bridge::Bridge::new(app.as_weak()), running:Arc::new(AtomicBool::new(false)) };
            crate::CTX.with(|slot| *slot.borrow_mut()=Some(ctx.clone()));
            let (tx,rx)=std::sync::mpsc::channel();
            ctx.run("Synthetic transfer",move |ctx| {
                ctx.bridge.approval_pending("BestSign-Push","Synthetischer Auftrag",5,1,60);
                rx.recv_timeout(std::time::Duration::from_secs(10)).unwrap();
                if outcome==2 {ctx.bridge.cancelled.store(true,Ordering::Release);}
                if outcome==0 {Ok("Die Bank hat den Auftrag angenommen.".into())} else {Err("Synthetische Ablehnung der Bank".into())}
            });
            let mut harness=harness(&app,1100.,680.);
            let deadline=std::time::Instant::now()+std::time::Duration::from_secs(5);
            while st.get_tan_kind()!=4 {
                assert!(std::time::Instant::now()<deadline); harness.run_steps(2); std::thread::sleep(std::time::Duration::from_millis(10));
            }
            harness.run_steps(3);
            assert!(st.get_show_tan());
            harness.get_by_label("Statusprüfung beenden");
            assert!(harness.query_by_label("TAN senden").is_none());
            assert!(harness.query_by_label("Freigabestatus prüfen").is_none());
            if let Some(path)=std::env::var_os("BANKINGCRAFT_APPROVAL_PREVIEW").filter(|_|outcome==0) {
                harness.render().unwrap().save(std::path::Path::new(&path).join("waiting.png")).unwrap();
            }
            tx.send(()).unwrap();
            while ctx.running.load(Ordering::Acquire) {
                assert!(std::time::Instant::now()<deadline); harness.run_steps(2); std::thread::sleep(std::time::Duration::from_millis(10));
            }
            harness.run_steps(3);
            let expected=match outcome {0=>"Die Bank hat den Auftrag angenommen.",1=>"Synthetische Ablehnung der Bank",_=>"Statusprüfung beendet. Bitte den Bankstatus prüfen, bevor du den Auftrag erneut sendest."};
            assert!(st.snapshot().tan_status.is_empty());
            if outcome==0 {
                assert!(!st.get_show_tan());assert_eq!(st.get_tan_kind(),0);
                assert!(st.get_tan_text().is_empty());
                assert_eq!(st.get_toast().text,expected);assert!(!st.get_toast().error);
                assert!(harness.query_by_label("Schließen").is_none());
            } else {
                assert!(st.get_show_tan());assert_eq!(st.get_tan_kind(),6);
                assert_eq!(st.get_tan_text(),expected);
                harness.get_by_label("Schließen");
            }
            assert!(harness.query_by_label("Statusprüfung beenden").is_none());
            assert!(harness.query_by_label("TAN senden").is_none());
            if let Some(path)=std::env::var_os("BANKINGCRAFT_APPROVAL_PREVIEW").filter(|_|outcome==0) {
                harness.render().unwrap().save(std::path::Path::new(&path).join("result.png")).unwrap();
            }
            crate::CTX.with(|slot| *slot.borrow_mut()=None);
        }
    });
}

#[test]
fn system_theme_tracks_changes_again_after_a_manual_override() {
    let app = AppWindow::new().unwrap();
    let st = app.global::<crate::AppState>();
    let mut harness = harness(&app, 1100., 680.);
    harness.input_mut().system_theme = Some(egui::Theme::Dark);
    harness.run_steps(3);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    st.set_theme_mode(1);
    harness.run_steps(3);
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
    st.set_theme_mode(0);
    harness.run_steps(3);
    assert_eq!(harness.ctx.theme(), egui::Theme::Dark);
    harness.input_mut().system_theme = Some(egui::Theme::Light);
    harness.run_steps(3);
    assert_eq!(harness.ctx.theme(), egui::Theme::Light);
}

fn balance_test_app() -> AppWindow {
    balance_test_app_with_amounts(100, -1234)
}

fn balance_test_app_with_amounts(booked: i64, pending_cents: i64) -> AppWindow {
    use crate::business_tests::{date, tx};
    let app = AppWindow::new().unwrap();
    let st = app.global::<crate::AppState>();
    st.set_unlocked(true);
    st.set_theme_mode(2);
    let mut vault = crate::store::Vault::default();
    let id = vault.merge_accounts(1, vec![banking::Account {
        product: "Demo current account".into(), account_number: "100000".into(), ..Default::default()
    }])[0];
    vault.accounts[0].balance = Some(banking::Balance {
        booked: rust_decimal::Decimal::from(booked), available: None,
        currency: "EUR".into(), date: date("2026-11-12"),
    });
    let mut pending = tx(pending_cents, "2026-11-13"); pending.pending = true;
    vault.merge_transactions(id, vec![pending, tx(-500, "2026-11-12")]);
    st.set_tx_account(1);
    st.set_tx_period(3);
    crate::view::refresh_all(&app, &vault, &mut crate::view::ViewState::default());
    app
}

#[test]
fn balance_labels_and_amounts_are_separate_and_visible_in_all_languages() {
    use egui_kittest::kittest::Queryable;
    for language in [i18n::Language::German, i18n::Language::English, i18n::Language::French, i18n::Language::Spanish] {
        i18n::with_language(language, || {
            let app = balance_test_app();
            let st = app.global::<crate::AppState>();
            for page in [0, 1, 2] {
                st.set_page(page);
                for width in [1100., 1360.] {
                    let harness = harness(&app, width, 1100.);
                    let current: Vec<_> = harness.query_all_by_label(i18n::tr("Saldo inkl. vorgemerkter Umsätze")).map(|n| n.rect()).collect();
                    let booked: Vec<_> = harness.query_all_by_label(i18n::tr("Gebuchter Saldo")).map(|n| n.rect()).collect();
                    assert!(!current.is_empty() && current.len() == booked.len(), "{language:?} page {page}");
                    let amounts: Vec<_> = harness.query_all_by_label("87,66 €").chain(harness.query_all_by_label("100,00 €")).map(|n| n.rect()).collect();
                    assert_eq!(amounts.len(), current.len() * 2);
                    for rect in current.iter().chain(&booked).chain(&amounts) {
                        assert!(rect.left() >= 0. && rect.right() <= width && rect.top() >= 0. && rect.bottom() <= 1100., "{language:?} page {page} width {width}: {rect:?}");
                    }
                    for amount in &amounts {
                        for label in current.iter().chain(&booked) {
                            let overlap = amount.intersect(*label);
                            assert!(overlap.width() <= 0.5 || overlap.height() <= 0.5, "balance overlaps label: {language:?} page {page}: {amount:?} {label:?}");
                        }
                    }
                }
            }
        });
    }
}

#[test]
#[ignore = "exports synthetic screenshots for visual review"]
fn render_balance_review() {
    let dir = std::env::temp_dir().join("bankingcraft-balance-review");
    std::fs::create_dir_all(&dir).unwrap();
    for (booked, pending, case) in [(-100, -1234, "negative"), (-10, 1234, "negative-booked")] {
        let app = balance_test_app_with_amounts(booked, pending);
        for (page, name) in [(0, "overview"), (1, "accounts"), (2, "transactions")] {
            app.global::<crate::AppState>().set_page(page);
            snapshot(&app, 1100, 1100, dir.join(format!("{case}-{name}.png")));
        }
    }
    for (code, language) in [("de", i18n::Language::German), ("en", i18n::Language::English), ("fr", i18n::Language::French)] {
        i18n::with_language(language, || {
            let app = balance_test_app();
            let st = app.global::<crate::AppState>();
            for (page, name) in [(0, "overview"), (1, "accounts"), (2, "transactions")] {
                st.set_page(page);
                for (mode, theme) in [(1, "light"), (2, "dark")] {
                    st.set_theme_mode(mode);
                    snapshot(&app, 1100, 1100, dir.join(format!("{code}-{name}-{theme}.png")));
                }
            }
        });
    }
    println!("{}", dir.display());
}

#[test]
fn paypal_setup_masks_secrets_and_clears_them_when_cancelled_or_provider_changes() {
    use egui_kittest::kittest::Queryable;
    i18n::with_language(i18n::Language::German, || {
        let app = AppWindow::new().unwrap(); let st = app.global::<crate::AppState>();
        st.set_unlocked(true); st.set_page(6); st.set_af_open(true); st.set_af_kind(3);
        st.set_af_user("synthetic-api-user".into());
        st.set_af_paypal_password("synthetic-api-password".into());
        st.set_af_paypal_signature("synthetic-api-signature".into());
        let mut harness = harness(&app, 1360., 1100.);
        assert_eq!(harness.query_all_by_role(egui::accesskit::Role::PasswordInput).count(), 2);
        harness.get_by_label("Abbrechen").click(); harness.run();
        assert!(!st.get_af_open()); assert!(st.get_af_user().is_empty());
        assert!(st.get_af_paypal_password().is_empty()); assert!(st.get_af_paypal_signature().is_empty());
        st.set_af_open(true); st.set_af_kind(3);
        st.set_af_paypal_password("synthetic-api-password".into());
        st.set_af_paypal_signature("synthetic-api-signature".into());
        harness.run(); harness.get_by_label("PIN/TAN (FinTS)").click(); harness.run();
        assert_eq!(st.get_af_kind(), 0);
        assert!(st.get_af_paypal_password().is_empty()); assert!(st.get_af_paypal_signature().is_empty());
    });
}

#[test]
#[ignore = "explicit offline screenshot export; no vault or network access"]
fn render_paypal_setup() {
    for (language, code) in [(i18n::Language::German, "de"), (i18n::Language::English, "en"), (i18n::Language::French, "fr"), (i18n::Language::Spanish, "es")] {
        i18n::with_language(language, || {
            let app = AppWindow::new().unwrap(); let st = app.global::<crate::AppState>();
            st.set_unlocked(true); st.set_page(6); st.set_af_open(true); st.set_af_kind(3); st.set_theme_mode(2);
            st.set_af_name("PayPal Demo".into()); st.set_af_user("demo_api.example.invalid".into());
            st.set_af_paypal_password("synthetic-password".into()); st.set_af_paypal_signature("synthetic-signature".into()); st.set_af_paypal_sandbox(true);
            for width in [1100, 1360] { snapshot(&app, width, 1100, std::env::temp_dir().join(format!("bankingcraft-paypal-{code}-{width}.png"))); }
        });
    }
}

#[test]
fn reader_pin_dialog_and_countdown_remain_visible_during_combined_refresh() {
    use banking::Interaction;
    use egui_kittest::kittest::Queryable;
    i18n::with_language(i18n::Language::German, || {
        let app=AppWindow::new().unwrap();let st=app.global::<crate::AppState>();
        st.set_unlocked(true);st.set_busy(true);st.set_busy_text("VR Bank: Salden und Umsätze abrufen …".into());
        let bridge=crate::bridge::Bridge::new(app.as_weak()).with_application_progress();
        bridge.reader_pin(30);bridge.progress("Native progress must not hide reader input");
        let mut harness=harness(&app,1100.,680.);
        harness.get_by_label("PIN-Eingabe am Kartenleser");
        harness.get_by_label("Bitte geben Sie die PIN Ihrer HBCI-Chipkarte am Kartenleser ein und bestätigen Sie mit OK.");
        harness.get_by_label("Automatischer Abbruch in 30 s.");
        assert!(harness.query_by_label("PIN-Eingabe").is_none());
        if let Some(path)=std::env::var_os("BANKINGCRAFT_READER_PIN_PREVIEW") {harness.render().unwrap().save(path).unwrap();}
        bridge.reader_pin(29);harness.run_steps(3);
        harness.get_by_label("Automatischer Abbruch in 29 s.");
        bridge.reader_pin_timed_out();assert!(bridge.cancelled());
        bridge.hardware_prompt(false,"");harness.run_steps(3);
        assert!(harness.query_by_label("PIN-Eingabe am Kartenleser").is_none());
        harness.get_by_label("VR Bank: Salden und Umsätze abrufen …");
    });
}
