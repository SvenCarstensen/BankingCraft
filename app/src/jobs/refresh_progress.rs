//! Per-account progress and live view updates while the bank worker continues.
use super::{AccountBatch, Ctx};
use crate::{AppState, ui::state::{RefreshAccountRow, RefreshStatus}, view};

pub(super) struct RefreshProgress<'a> {
    ctx: &'a Ctx,
    rows: Vec<RefreshAccountRow>,
}

impl<'a> RefreshProgress<'a> {
    pub(super) fn new(ctx: &'a Ctx, access_id: u32, selected: Option<&AccountBatch>) -> Self {
        let ids = match selected {
            Some(accounts) => accounts.iter().map(|(_, id)| *id).collect(),
            None => ctx.vault.lock().unwrap().accounts.iter()
                .filter(|a| a.access_id == access_id).map(|a| a.id).collect::<Vec<_>>(),
        };
        let mut progress = Self { ctx, rows: Vec::new() };
        progress.accounts(&ids);
        progress
    }

    pub(super) fn accounts(&mut self, ids: &[u32]) {
        self.rows = {
            let vault = self.ctx.vault.lock().unwrap();
            ids.iter().filter_map(|id| vault.account(*id)).map(|stored| {
                let account = &stored.account;
                RefreshAccountRow {
                    id: stored.id,
                    name: if stored.display_name.is_empty() {
                        view::bank_account_name(account).to_string()
                    } else { stored.display_name.clone() },
                    number: if account.iban.is_empty() {
                        account.account_number.clone()
                    } else {
                        account.iban.chars().filter(|c| !c.is_whitespace()).collect::<Vec<_>>()
                            .chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join(" ")
                    },
                    status: if (30..=39).contains(&account.kind) {
                        RefreshStatus::Skipped
                    } else { RefreshStatus::Waiting },
                }
            }).collect()
        };
        self.publish(false);
    }

    pub(super) fn status(&mut self, id: u32, status: RefreshStatus) {
        self.set_status(id, status);
        self.publish(false);
    }

    pub(super) fn batch_started(&mut self) {
        for row in &mut self.rows {
            if row.status == RefreshStatus::Waiting { row.status = RefreshStatus::Batch; }
        }
        self.publish(false);
    }

    pub(super) fn finished(&mut self, id: u32, fetched: bool, warning: bool) {
        self.set_status(id, if warning { RefreshStatus::Warning }
            else if fetched { RefreshStatus::Done } else { RefreshStatus::Skipped });
        self.publish(fetched);
    }

    fn set_status(&mut self, id: u32, status: RefreshStatus) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.id == id) {
            row.status = status;
        }
    }

    fn publish(&self, refresh: bool) {
        let rows = self.rows.clone();
        let vault = self.ctx.vault.clone();
        self.ctx.bridge.update_ui(move |app| {
            app.global::<AppState>().set_busy_accounts(rows);
            if refresh {
                let vault = vault.lock().unwrap();
                crate::VIEW.with(|vs| view::refresh_all(app, &vault, &mut vs.borrow_mut()));
            }
        });
    }
}
