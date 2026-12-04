//! Export of the currently visible transactions (CSV for spreadsheets, camt.052 for
//! accounting software, PDF for reading and printing).

mod pdf;
pub(crate) use pdf::{pdf, PdfSelection};

use crate::categorize::categorize;
use crate::store::Vault;
use crate::view::account_label;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};

pub(crate) enum Format {
    Csv,
    Camt052,
    Pdf,
}

pub(crate) fn choose_path(app: &crate::AppWindow, format: Format) -> Option<PathBuf> {
    let settings = crate::store::default_path().with_file_name("export.json");
    let (title, label, extension, prefix) = match format {
        Format::Csv => ("Umsätze als CSV speichern", "CSV", "csv", "bankingcraft-umsaetze"),
        Format::Camt052 => ("Umsätze als camt.052 speichern", "camt.052", "xml", "bankingcraft-camt052"),
        Format::Pdf => ("Umsätze als PDF speichern", "PDF", "pdf", "bankingcraft-umsaetze"),
    };
    let mut dialog = rfd::FileDialog::new()
        .set_title(i18n::tr(title))
        .add_filter(label, &[extension])
        .set_directory(target_dir(&settings))
        .set_file_name(format!("{prefix}-{}.{extension}", Local::now().format("%Y%m%d-%H%M%S")));
    app.with_native(|window| dialog = dialog.clone().set_parent(window));
    // Keep the exact path confirmed by the native dialog, including overwrite confirmation.
    let selected = dialog.save_file();
    if remember_dir(&settings, selected.as_deref()).is_err() {
        log::warn!("Der zuletzt gewählte Exportordner konnte nicht gespeichert werden");
    }
    selected
}

#[derive(Serialize, Deserialize)]
struct ExportPreferences {
    directory: PathBuf,
}

fn remembered_dir(settings: &Path) -> Option<PathBuf> {
    let file = std::fs::File::open(settings).ok()?;
    if file.metadata().ok()?.len() > 65_536 { return None; }
    let mut bytes = Vec::new();
    file.take(65_537).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 65_536 { return None; }
    let preferences: ExportPreferences = serde_json::from_slice(&bytes).ok()?;
    let directory = preferences.directory;
    (directory.is_absolute() && directory.is_dir()).then_some(directory)
}

fn remember_dir(settings: &Path, selected: Option<&Path>) -> std::io::Result<()> {
    // Cancelling a dialog must not replace the previous choice.
    let Some(selected) = selected else { return Ok(()); };
    let directory = selected.parent()
        .filter(|directory| directory.is_absolute() && directory.is_dir())
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "Invalid export directory"))?
        .to_path_buf();
    if let Some(parent) = settings.parent() { std::fs::create_dir_all(parent)?; }
    crate::private_file::replace(settings, &serde_json::to_vec(&ExportPreferences { directory })?)
}

fn target_dir(settings: &Path) -> PathBuf {
    if let Some(directory) = remembered_dir(settings) { return directory; }
    directories::UserDirs::new()
        .map(|u| u.download_dir().filter(|d| d.is_dir()).unwrap_or(u.home_dir()).to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn csv_field(s: &str) -> String {
    // Bank-supplied names and purposes are untrusted spreadsheet input. Quote
    // fields and prefix dangerous text with a tab (OWASP Excel mitigation).
    let first = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}').chars().next();
    if matches!(first, Some('=' | '+' | '-' | '@' | '＝' | '＋' | '－' | '＠')) {
        return format!("\"\t{}\"", s.replace('"', "\"\""));
    }
    if s.contains([';', '"', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

pub(crate) fn csv_content(v: &Vault, idx: &[usize]) -> String {
    let headers = ["Konto", "Buchungstag", "Valuta", "Name", "IBAN", "BIC", "Verwendungszweck", "Buchungstext", "Kategorie", "Betrag", "Währung", "Status"];
    let mut out = format!("\u{feff}{}\r\n", headers.map(i18n::tr).join(";"));
    for &i in idx {
        let Some(t) = v.transactions.get(i) else { continue };
        let row = [
            account_label(v, t.account_id),
            if t.tx.date_unknown { String::new() } else { t.tx.booking_date.format("%d.%m.%Y").to_string() },
            if t.tx.date_unknown { String::new() } else { t.tx.value_date.format("%d.%m.%Y").to_string() },
            t.tx.counterparty_name.clone(),
            t.tx.counterparty_iban.clone(),
            t.tx.counterparty_bic.clone(),
            t.tx.purpose.clone(),
            t.tx.posting_text.clone(),
            v.category_label(&categorize(t, v)).to_string(),
            format!("{:.2}", t.tx.amount).replace('.', ","),
            t.tx.currency.clone(),
            i18n::tr(if t.tx.pending { "vorgemerkt" } else { "gebucht" }).to_string(),
        ];
        // The amount is generated from Decimal, so negative numbers stay numeric.
        out.push_str(&row.iter().enumerate().map(|(column, f)| if column == 9 { f.clone() } else { csv_field(f) }).collect::<Vec<_>>().join(";"));
        out.push_str("\r\n");
    }
    out
}

pub fn csv(v: &Vault, idx: &[usize], path: &Path) -> Result<(), String> {
    let out = csv_content(v, idx);
    crate::private_file::replace(path, out.as_bytes()).map_err(|e| e.to_string())
}

fn x(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// camt.052.001.08 account report, one report per account.
pub(crate) fn camt052_content(v: &Vault, idx: &[usize]) -> String {
    let mut by_account: std::collections::BTreeMap<u32, Vec<usize>> = std::collections::BTreeMap::new();
    for &i in idx {
        if let Some(t) = v.transactions.get(i) {
            by_account.entry(t.account_id).or_default().push(i);
        }
    }
    let now = Local::now();
    let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<Document xmlns=\"urn:iso:std:iso:20022:tech:xsd:camt.052.001.08\">\n<BkToCstmrAcctRpt>\n");
    xml.push_str(&format!("<GrpHdr><MsgId>BANKINGCRAFT-{}</MsgId><CreDtTm>{}</CreDtTm></GrpHdr>\n", now.format("%Y%m%d%H%M%S"), now.format("%Y-%m-%dT%H:%M:%S")));
    for (acc_id, list) in by_account {
        let Some(acc) = v.account(acc_id) else { continue };
        let account_identifier = if acc.account.iban.is_empty() {
            format!("<Othr><Id>{}</Id></Othr>", x(&acc.account.account_number))
        } else { format!("<IBAN>{}</IBAN>", x(&acc.account.iban)) };
        xml.push_str(&format!(
            "<Rpt><Id>{}-{}</Id><CreDtTm>{}</CreDtTm><Acct><Id>{}</Id><Ccy>{}</Ccy></Acct>\n",
            acc_id,
            now.format("%Y%m%d"),
            now.format("%Y-%m-%dT%H:%M:%S"),
            account_identifier,
            x(&acc.account.currency)
        ));
        if let Some(b) = &acc.balance {
            let (balance_code, amount) = if crate::paypal::is_paypal(v, acc_id) { ("CLAV", b.available) } else { ("CLBD", Some(b.booked)) };
            if let Some(amount) = amount {
                xml.push_str(&format!(
                "<Bal><Tp><CdOrPrtry><Cd>{balance_code}</Cd></CdOrPrtry></Tp><Amt Ccy=\"{}\">{:.2}</Amt><CdtDbtInd>{}</CdtDbtInd><Dt><Dt>{}</Dt></Dt></Bal>\n",
                x(&b.currency),
                amount.abs(),
                if amount.is_sign_negative() { "DBIT" } else { "CRDT" },
                b.date.format("%Y-%m-%d")
                ));
            }
        }
        for i in list {
            let t = &v.transactions[i].tx;
            let credit = !t.amount.is_sign_negative();
            let (party, acct) = if credit { ("Dbtr", "DbtrAcct") } else { ("Cdtr", "CdtrAcct") };
            let party_account = if t.counterparty_iban.is_empty() { String::new() }
                else { format!("<{acct}><Id><IBAN>{}</IBAN></Id></{acct}>", x(&t.counterparty_iban)) };
            xml.push_str(&format!(
                "<Ntry><Amt Ccy=\"{ccy}\">{amt:.2}</Amt><CdtDbtInd>{ind}</CdtDbtInd><Sts><Cd>{sts}</Cd></Sts>{dates}<BkTxCd/>\
<NtryDtls><TxDtls><Refs><EndToEndId>{e2e}</EndToEndId>{mref}</Refs><RltdPties><{party}><Pty><Nm>{name}</Nm></Pty></{party}>{party_account}</RltdPties><RmtInf><Ustrd>{purpose}</Ustrd></RmtInf><AddtlTxInf>{posting}</AddtlTxInf></TxDtls></NtryDtls></Ntry>\n",
                ccy = x(&t.currency),
                amt = t.amount.abs(),
                ind = if credit { "CRDT" } else { "DBIT" },
                sts = if t.pending { "PDNG" } else { "BOOK" },
                dates = if t.date_unknown { String::new() } else { format!("<BookgDt><Dt>{}</Dt></BookgDt><ValDt><Dt>{}</Dt></ValDt>", t.booking_date.format("%Y-%m-%d"), t.value_date.format("%Y-%m-%d")) },
                e2e = if t.end_to_end_id.is_empty() { "NOTPROVIDED".into() } else { x(&t.end_to_end_id) },
                mref = if t.mandate_id.is_empty() { String::new() } else { format!("<MndtId>{}</MndtId>", x(&t.mandate_id)) },
                name = x(&t.counterparty_name),
                purpose = x(&t.purpose),
                posting = x(&t.posting_text),
            ));
        }
        xml.push_str("</Rpt>\n");
    }
    xml.push_str("</BkToCstmrAcctRpt>\n</Document>\n");
    xml
}

pub fn camt052(v: &Vault, idx: &[usize], path: &Path) -> Result<(), String> {
    let xml = camt052_content(v, idx);
    crate::private_file::replace(path, xml.as_bytes()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod directory_tests {
    use super::*;

    #[test]
    fn export_directory_persists_across_formats_and_restarts_and_survives_cancellation() {
        let root = std::env::temp_dir().join(format!("bankingcraft-export-dir-{:016x}", rand::random::<u64>()));
        let settings = root.join("preferences/export.json");
        let fallback = target_dir(&settings);
        remember_dir(&settings, None).unwrap();
        assert!(!settings.exists());
        for extension in ["pdf", "csv", "xml"] {
            let directory = root.join(format!("Ablage für {extension}"));
            std::fs::create_dir_all(&directory).unwrap();
            remember_dir(&settings, Some(&directory.join(format!("Umsätze.{extension}")))).unwrap();
            // Read fresh from disk, as the next export or a restarted app does.
            assert_eq!(target_dir(&settings), directory);
            let saved = std::fs::read(&settings).unwrap();
            remember_dir(&settings, None).unwrap();
            assert_eq!(std::fs::read(&settings).unwrap(), saved);
            assert_eq!(target_dir(&settings), directory);
            assert!(!String::from_utf8(saved).unwrap().contains("Umsätze"), "store only the directory");
        }
        let remembered = target_dir(&settings);
        std::fs::remove_dir(&remembered).unwrap();
        assert_eq!(target_dir(&settings), fallback, "unavailable folders use the default");
        for invalid in ["{}", "invalid", "{\"directory\":\"relative/path\"}"] {
            std::fs::write(&settings, invalid).unwrap();
            assert_eq!(target_dir(&settings), fallback);
        }
        std::fs::write(&settings, " ".repeat(65_537)).unwrap();
        assert_eq!(target_dir(&settings), fallback);
        std::fs::write(&settings, serde_json::to_vec(&ExportPreferences { directory: settings.clone() }).unwrap()).unwrap();
        assert_eq!(target_dir(&settings), fallback, "a regular file is not a directory");
        std::fs::remove_dir_all(root).unwrap();
    }
}
