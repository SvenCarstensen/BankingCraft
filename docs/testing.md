# Testing

## Version 0.2.5 release preparation — December 4, 2026

The versioned workspace passed **216 tests** (8 explicitly ignored tests), and
**25 release-tooling tests** passed. The RustSec audit passed with no vulnerability,
unsoundness or yanked-crate failures; the four existing unmaintained-package
warnings remain visible. Clippy with warnings treated as errors, a local Debug
build, version metadata and the license bundle for 508 external packages also
passed.

New coverage checks full last/previous calendar months, year boundaries, leap
years, inclusive custom ranges, invalid dates and the All default on entry and
account changes. Export tests cover the selected transaction order, CSV/XML
content, chosen filenames and folders, replacement and temporary-file cleanup.
The shared export directory is read back from disk across format changes;
cancellation leaves it unchanged and missing, invalid or unavailable preferences
use the default folder.

Synthetic German and French PDFs were rendered for visual inspection. Extracted
PDF text verified the exact transaction selection/order, both currencies,
unknown dates, pending items, Unicode and all 220 repetitions in a long purpose.
The transaction toolbar was checked at 1100 and 1360 pixels in all four languages.
These checks do not replace interactive validation on every platform.

A reported missing-font error stopped the 0.2.5 publication before a tag or release
was created. A regression reproduced the failure with symbols and emoji. Missing
glyphs now use explicit Unicode labels instead of aborting; bundled fonts are
included in the fallback chain and bitmap emoji rendering is enabled. Tests cover
unassigned/private-use/noncharacter codepoints, formatting characters, multiple
scripts, output-file replacement and an environment without system fonts. Rendered
PDFs and extracted text confirm the labels, following text, selected transaction
order and complete long references. The six-page report was visually inspected.
The corrected source subsequently passed hosted CI on Linux, Windows and macOS,
plus the dependency audit. Publication was then requested again and uses fresh
packages from the corrected source. Local development used Debug builds throughout.

The release uses the existing hosted Linux x64, Windows x64 and macOS ARM64
pipeline, including native offline validation, packaged startup checks and Apple
signing/notarization. Tests use synthetic data; no live bank retrieval or payment
was performed for this change. Local development continues to use Debug builds.

## Version 0.2.4 release preparation — December 3, 2026

The 0.2.4 change passed **207 workspace tests** (8 explicitly ignored tests),
Clippy with warnings treated as errors, a Debug build, **25 release-tooling tests** and native offline tests
with ASan/UBSan. The packaged native runtime also passed the payment protocol
regressions and exact 140-character XML checks in all nine payment/format combinations.

Purpose validation covers 0–141 characters, umlauts, spaces, punctuation and line
breaks, preserves stricter limits, and accepts a 39-character reference through
the worker adapter. UI tests retain the waiting dialog until a result arrives,
close it on success and preserve rejection/cancellation results. IPC tests prove
confirmed instant execution produces one payment request and no status query.
The comparison operator in the original `39>35` error remains readable.

Release preparation found that `pin-project-lite` 0.2.17 had been withdrawn from
crates.io. The lockfile uses 0.2.19; no other external dependency was updated.
The RustSec audit retains its policy of denying unsound or yanked dependencies.

The release uses the existing hosted Linux x64, Windows x64 and macOS ARM64
pipeline, including license checks, native offline validation, packaged startup
checks and Apple signing/notarization. Tests use synthetic data and do not send
real payments. The installed local development app remains a Debug build.

## Version 0.2.3 release preparation — December 2, 2026

The versioned 0.2.3 workspace passed **205 tests** (8 explicitly ignored tests),
Clippy with warnings treated as errors, a Debug build and **25 release-tooling tests**.
The RustSec audit passed with no vulnerability, unsoundness or yanked-crate failures;
the four previously documented unmaintained-package warnings remain visible.

History regressions cover saved drafts, failed/cancelled/interrupted submissions,
uncertain results, successful transmission, later status confirmation and imported
legacy entries. Accepted orders and their earlier snapshots remain hidden after
reopening the encrypted vault, while the stored records remain intact. Searching,
sorting and filtering cannot expose them, and a selected detail closes after
acceptance. Other activities remain visible.

The full suite also exposed two category UI tests tied to November 2026. Their
synthetic booking dates now follow the current analysis month, preserving the
existing assertions after a calendar change. This adjusts test data only.

Version metadata and the license bundle for 488 external packages are consistent.
The release uses the existing hosted Linux x64, Windows x64 and macOS ARM64
pipeline, including native offline validation, packaged startup checks and Apple
signing/notarization. No live bank retrieval or payment was performed locally.

## Version 0.2.2 release preparation — November 30, 2026

The versioned 0.2.2 workspace passed **204 tests** (8 explicitly ignored tests),
Clippy with warnings treated as errors, a Debug build and **25 release-tooling tests**.
Workspace and macOS bundle versions agree. The release uses the existing hosted
Linux x64, Windows x64 and macOS ARM64 pipeline; publication depends on its native
checks, tests, packaging and startup validation, including Apple signing and
notarization for macOS. No live bank retrieval or payment was performed locally.

The separate RustSec check identified RUSTSEC-2026-0592 in `url` 2.5.8 during
release preparation. Publication was cancelled before a release existed, and the
lockfile was updated to the patched `url` 2.5.9 and its required
`form_urlencoded` 1.2.3 dependency. The license bundle and release packages are
regenerated from the corrected commit.
The corrected lockfile passed `cargo audit --deny unsound --deny yanked`; the
four existing unmaintained-package warnings remain visible and no advisory is
ignored. The 204 workspace tests, Clippy, Debug build and license check passed again.

## Account refresh progress — November 30, 2026

The busy dialog lists each account with its display name, IBAN/account number and
retrieval status. Completed accounts refresh the background view while subsequent
accounts are still loading. Synthetic full-access and scoped-refresh tests verify
balances, transactions, totals and sync timestamps before the next account returns,
including native progress suppression and the card-account batch path. The existing
shared bank request is retained; its selected accounts remain visible during retrieval.
Queued updates are discarded after a vault
lock or session change. The dialog layout is checked at 1100 × 680 and 1360 × 860
in dark and light themes.

`./scripts/test-business.sh` passed after integration with the current 0.2.1 sources:
204 tests, 8 explicitly ignored tests, license verification and Clippy with warnings
treated as errors. The checks use synthetic accounts; no live bank retrieval was
performed.

## Version 0.2.1 release preparation — November 18, 2026

Local macOS verification passed **202 workspace tests** (8 ignored), Clippy with warnings
as errors, the Debug build, **25 release-tooling tests**, version consistency and the
license bundle for **488 external packages**. Native IPC, adapter and payment tests pass;
the Unix C harnesses use ASan/UBSan. The new payment suite exercises the real pinned
AqBanking provider, parser, serializer, XML exporter, result handlers and worker dispatch:

- HKIPZ versions 1/2, explicit account/PIN-TAN/VoP/status permissions, bank-specific
  format selection and HISPAS fallback. Unsupported jobs never become standard transfers.
- `INST`, the immediate-execution marker, conditional prohibition of SEPA conversion and
  unchanged payment bytes through preparation. Nine XML variants cover instant, scheduled
  and standard transfers in pain.001.001.09, pain.001.001.03 and pain.001.003.03.
- HKCSE with a future execution date and the bank's minimum/maximum lead time; acceptance
  codes remain distinct from actual execution. Wrong dates and missing permissions stop
  before dispatch.
- All instant-payment states, rejected/unknown responses, account/reference correlation,
  and the distinction between failure of a status query and failure of the original payment.
- One initial payment followed only by bounded HKIPS requests, bank waiting intervals,
  cancellation, failed persistence, transport loss and recovery after restart. The encrypted
  bank reference is saved before another query. An unresolved order remains checkable if
  the execution report arrived but the worker's final acknowledgement was lost.
- Old-vault compatibility, explicit capability gating in the form, retained template mode,
  and pending/rejected status labels in the outgoing list.

The Linux release checks exposed upstream leaks in SEPA export groups, control sums,
schema search paths, transfer descriptors and the user-supported format parser.
The reproducible AqBanking patch frees
these objects at their owners; the payment suite covers these paths with Linux
LeakSanitizer enabled.

The native payment test aborts network `connect` calls, allowing only local Unix sockets
for Linux PC/SC initialization, and substitutes the worker's final sending function with
a synthetic callback. The Rust IPC fixtures use
local pipes only. Existing VoP/BestSign regressions continue to cover recipient mismatch,
push approval, rejection, polling and cancellation. No real bank connection, PIN/TAN,
card access or payment is used by these checks. They do **not** establish production
Postbank acceptance or settlement of either new payment type.

The Unix-only pipe fixtures and their interaction helper share the same platform guard.
Clippy for all targets of `bankingcraft-aqbanking` also passes when cross-checking
`x86_64-pc-windows-gnu`; the release workflow separately checks Windows MSVC.

Commands: `cargo test --workspace --locked`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo build --locked`,
`python3 -m unittest discover -s scripts/tests -v`, `python3 scripts/test-native.py`,
`python3 scripts/test-native-adapter.py` and `python3 scripts/test-native-payments.py`.
The release workflow repeats the required checks on GitHub-hosted platforms and publishes
only after package startup checks and macOS signing/notarization succeed. This preparation
record does not claim that an unfinished release run has already passed.

## Version 0.2.0 release preparation — November 17, 2026

The normal build uses the publisher's FinTS registration and does not read the temporary
machine-local test configuration. The macOS preparation passed **193 workspace tests**
(8 ignored), Clippy with warnings treated as errors, **25 release-tooling tests**, native
IPC and ASan/UBSan adapter checks, version consistency and the license bundle for
**488 external packages**. Local offline verification covers:

- BestSign method selection and legacy migration, pending/success/rejected/cancelled
  responses, bank-supplied polling intervals and limits, manual fallback, a single HKVPA
  submission and subsequent status-only polling. Native VoP tests retain confirmation
  for mismatches, incomplete results and non-Postbank dialogs. Linux LeakSanitizer exposed
  missing cleanup of the upstream VoP result's owned strings; the source patch and native
  regressions cover direct/list destruction, replaced fields and empty results.
- Chip-card batching: four native read jobs share one provider dispatch; 18 synthetic
  accounts use two IPC batches instead of 36 single reads. Tests cover per-account dates,
  partial failures, invalid result sets, read-only dispatch and no automatic retry.
- Reader PIN callback pairing, countdown, cancellation, duplicate events, deadline expiry
  and worker termination. Tests shorten the deadline; the production limit is 30 seconds.
- Encrypted history persistence, interrupted jobs, bank-accepted and uncertain payment
  outcomes, search/filter/sort, repeat-to-draft, lock cleanup and legacy action labels.
  Layout checks cover full untruncated text, row separation and clicking, narrow windows,
  all four languages and a 5,000-entry history.
- Account-specific templates, amount/reference preservation, duplicate names, deletion,
  draft loading and removal of old execution dates and payment identifiers.
- Notification event selection, one completion per synchronization, reader prompt changes
  without repeated countdown alerts, cancellation/error outcomes and fixed translated text.
  The native macOS notification permission and quiet bundled sound were also checked locally;
  this does not establish behavior under every Focus or system-notification configuration.

The validation commands are `cargo test --workspace --locked`,
`cargo clippy --workspace --all-targets --locked -- -D warnings`,
`python3 -m unittest discover -s scripts/tests -v`, `python3 scripts/test-native.py`
and `python3 scripts/test-native-adapter.py`. Native adapter checks use ASan/UBSan on Unix.
Version consistency and the regenerated license bundle are checked before publication.
All automated bank tests use synthetic data, temporary vaults and simulated bank replies;
they neither contact a bank nor submit a payment.

The user reported a bank-accepted Postbank transfer during local testing. Earlier macOS
Postbank and VR Bank retrieval checks remain the scope of live-bank evidence. Settlement,
other bank/reader combinations and the elapsed-time improvement of batching have not been
independently measured. The versioned GitHub release run separately requires all three
platform package checks, including macOS signing and notarization, before publication.

## Version 0.1.1 release preparation — November 16, 2026

The 25 credential-free signing, packaging and runner-retry regression tests pass.
They cover bounded Apple network retries, submission-ID reuse, rejected notarizations,
credential cleanup, runner allocation classification and the automatic retry limit.
Version consistency, the license bundle for 488 external packages and workflow syntax
also pass. The version bump changes no external dependency or application feature.

The retry policy was also exercised on GitHub at commit
`69541b8b1b34d7bee26e02a8748fca12548cb9ce`: the
[retry controller](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43899269902)
restarted a confirmed hosted-runner allocation failure, and the
[Apple signing check](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43896497997)
succeeded on its second attempt. The
[signed package dry run](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43896503988/job/133401384807)
recovered from a temporary Apple failure during DMG stapling and passed Gatekeeper.
That job was an Intel build before the ARM64-only policy; version 0.1.1 builds only ARM64 for macOS.

The versioned release workflow independently builds and checks Linux x64, Windows x64
and macOS ARM64, including signing/notarization of the macOS app and DMG. Publication
requires all package jobs to pass; the preparation results above are not a claim that
an unfinished release run has succeeded. See the
[release workflow runs](https://github.com/SvenCarstensen/BankingCraft/actions/workflows/release.yml)
for the version-specific result.

## Cross-platform release pipeline — November 16, 2026

The release preparation was validated on `master` commit
`6614366566a5aaffd2f60dafbd59624e36dc8951` before the 0.1.0 version bump:

- [CI](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43871846683): all desktop
  tests, Clippy and release builds passed on Linux, Windows and macOS; the 12 signing and
  packaging regression checks also passed.
- [Dependency audit](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43871846505):
  RustSec and native/transitive library checks passed on all three platforms. The macOS
  job needed one targeted retry after GitHub could not allocate a hosted runner.
- [Full signed package run](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43871879543):
  the Linux AppImage started, the Windows installer passed installation/startup/uninstallation,
  and Apple accepted the app and DMG for both Apple Silicon and Intel without issues.
  Stapling, Gatekeeper assessment and startup from each mounted DMG passed.
- The separate [Apple credential and signing check](https://github.com/SvenCarstensen/BankingCraft/actions/runs/43877392661)
  passed. Both downloaded macOS artifacts were independently checked on a Mac for the
  expected build commit, Developer ID authority, team `Y322FFQ9N6`, hardened runtime,
  timestamp, strict deep signature validity and stapled app/DMG notarization tickets.

The above was a dry run with publishing disabled. The version 0.1.0 publication workflow
rebuilds the versioned artifacts and repeats the same checks before publishing them.
These checks do not validate live bank access or payment submission on every platform.

## Overview layout and sidebar — November 15, 2026

The overview regression checks the rendered bounds of all six cards: both cards in
each row share their top and bottom edges, stay within the window width and do not
overlap the next row. It covers 1100, 1360 and 1900 pixel widths, populated and empty
lists, and a long standing-order list that grows and shrinks within the same session.
The group-filter interaction regression also passes. The focused UI suite passed
11 tests (2 screenshot exporters ignored), followed by Clippy and the local macOS
release build with `local-fints-test`.

```sh
cargo test -p bankingcraft --locked overview_cards_share_row_heights_after_content_changes_and_resize
```

Set `BANKINGCRAFT_LAYOUT_REVIEW` to a local output directory to save synthetic
overview screenshots. The sidebar places Categories below Bank connections and Lock
vault after Settings. Lock vault uses the same hover color and rounded background
as the other navigation items. README screenshots are regenerated from fictional
demo data with `cargo test -p bankingcraft --locked export_english_showcase -- --ignored`.

Before committing, `./scripts/test-business.sh` passed for the normal build:
164 workspace tests passed (8 ignored), the license bundle for 488 external packages
was verified, and Clippy passed with warnings treated as errors. The six English
README screenshots were exported and visually reviewed; the lock action is also
translated in English, French and Spanish.

## Category management — November 15, 2026

Offline regressions cover creating categories and renaming or deleting both custom and
built-in categories, duplicate and reserved names, old vaults without a category registry,
and reassignment of manual
transaction categories and learned rules. Interactive UI tests check the dedicated page,
cancelled deletion, filters, details, reports and encrypted persistence. Failed saves and
locked/busy vaults must leave the stored data unchanged; vault resets clear the editor.

The category page is checked in all four languages and both themes at 1100 × 680,
including the sidebar order below Bank connections. Built-in identities and colors survive
renaming; repeated deletion redirects and default categorization survive reloading.
Custom names remain untranslated. The category checkpoint passed 163 workspace tests
(8 ignored), license-bundle verification and Clippy with warnings as errors.
To run the focused checks:

```sh
cargo test -p bankingcraft --locked categories
```

Set `BANKINGCRAFT_CATEGORY_REVIEW` to a local output directory to also export synthetic
screenshots from the page test. No real bank data or payment submission is involved.

## Payment-order navigation badge — November 15, 2026

The navigation badge counts all entries shown in Payment orders, including saved,
sent and review-required orders. Empty lists have no badge; the accessible navigation
label includes the count when present.

The existing `render_payment_pages` exporter passed with synthetic data. The German
and French order pages were visually inspected at 1100 pixels: the badge shows all
three sample orders, and the longer French label leaves room for the count. The
existing payment-form test, Clippy with warnings as errors and the macOS release
build also passed with `local-fints-test`. The updated app was installed and opened;
no real payment was created or submitted for this check.

Before committing, `./scripts/test-business.sh` also passed for the normal build:
license-bundle verification, the complete workspace test suite and Clippy.

To reproduce the synthetic screenshots:

```sh
cargo test -p bankingcraft --locked render_payment_pages -- --ignored
```

The exporter writes into `bankingcraft-egui-payment-review` in the operating system's
temporary directory.

## AqBanking migration and removal — November 15, 2026

The current runtime uses AqBanking and Libchipcard. The old `fints` and `cardreader`
implementations, protocol simulator tests, custom cryptography and bank-response
parsers have been removed. Shared models/local validation live in
`crates/banking-models`; scoped-refresh tests use a backend double. Export tests
inspect XML directly. Older test counts and bank/hardware successes below are
historical and do not validate the native integration.

See [native banking](native-banking.md) for build/test commands and
[security hardening](security-hardening.md) for internal evidence and open external
review. Automated checks are offline/synthetic. Separate authorized live checks on
macOS completed Postbank PIN/TAN account, balance and transaction retrieval, including
credit-card transactions. The user also confirmed the account/operation progress
display. A subsequent VR Bank Nord RDH refresh used one native worker through the
last account and closed it afterwards; the user confirmed a single PIN entry on the
cyberJack. No real payment was submitted. Other card/reader combinations remain
unverified.

The migration workspace run passed 155 tests, with 8 ignored by the default runner;
Clippy with warnings as errors and the macOS release build passed. Native offline
and ASan/UBSan regressions cover repeated snapshot groups, setup/TAN-medium repair,
account capabilities, credit-card job selection, CAMT entry amounts and currencies,
unused empty balances and malformed amounts. A UI-backed synthetic refresh test
checks the account/balance/transaction status sequence for full and scoped refreshes,
including native progress suppression and shared cancellation.

Additional regressions cover automatic card-context matching, refusal of ambiguous
matches, token reuse across balance/transaction reads, session teardown, rejection
of payments or identity changes in a read session, and cancellation after a vault
generation change. Imported access-name cleanup preserves account history and native
state. Balance tests keep depots visible without treating their absent balance as a
missing cash balance; actual missing balances and currency totals remain intact.


Run from the repository root:

```sh
./scripts/test-business.sh
```

The script first uses Python 3 to verify the license bundle against the lockfile,
package manifests and recorded hashes. It then runs tests for every Rust package
and Clippy with warnings treated as errors. It does not change a production vault,
contact a bank or require a card reader. Tests use fictional accounts, temporary
encrypted vaults and simulated FinTS/PayPal transports. Unexpected network calls
fail the relevant flow test.

## Historical verification — November 14, 2026

- Bank-directory regression tests retain newer Sparda, Marcard, Warburg, Renault
  and IKB URLs while checking the verified Commerzbank/NATIONAL-BANK host updates.
- PayPal tests cover encoded API credentials, fixed live/sandbox destinations,
  read-only methods, signed net amounts and fees, separate currencies, 100-result
  limits, warning 11002, overlapping windows and conflicting duplicates.
- Invalid responses, unsupported financial records, incomplete results, cancellation
  and failed requests cannot produce a successful partial snapshot. Only complete
  snapshots are committed through the encrypted vault's atomic edit path.
- Stable PayPal IDs replace pending entries without losing manual categories.
  Scoped refreshes preserve other wallets and older history. Available PayPal funds
  are not added to pending amounts or presented/exported as a booked balance.
- Tests verify encrypted credentials on disk, password changes and rollback when
  credentials are corrupt; form masking and clearing on cancel/provider/vault changes;
  exclusion from payment accounts; and currency separation in summaries and EUR reports.
- PayPal setup screenshots were rendered in German, English, French and Spanish at
  1100 and 1360 pixels. German mixed bank/PayPal balance views were also inspected.
  These use synthetic data only; no real PayPal credentials or live requests are used.
- The full workspace suite passed **248 tests**, with six explicit screenshot exporters
  ignored by default. Clippy and the normal macOS release build passed. Historical
  counts below belong to their dated implementation stages. GitHub CI checks the
  corresponding revision on all three supported operating systems.

For reproducible PayPal visual checks:

```sh
cargo test -p bankingcraft --locked render_paypal_setup -- --ignored
cargo test -p bankingcraft --locked render_paypal_balances -- --ignored
```

These write `bankingcraft-paypal-*.png` into the operating system's temporary directory.
PayPal remains experimental and unverified with a real account. Only Postbank PIN/TAN
and VR Bank Nord RDH-7 retrieval have been confirmed in the tested real-bank setups.

## Automation and synchronization — November 14, 2026

The GitHub workflows in `.github/workflows/` test macOS 15, Windows 2025 and Ubuntu
24.04 with Rust 1.99.1: license hashes, workspace tests, Clippy and normal release
builds without `local-fints-test`. They use no real banking data or test product ID.
RustSec checks also run weekly. Known vulnerabilities, unsoundness and yanked
packages fail the audit; unmaintained-package warnings remain visible.

**Synchronize transactions** first sends saved orders for the selection. Global
synchronization processes all outgoing orders before the first balance/transaction
request, including across bank connections. Single-account and group synchronization
remain scoped to their accounts. Errors or cancellation stop the operation before
retrieval; uncertain orders are not sent again. Regression tests verify ordering,
fresh bank state after submission and durable protection against duplicate submission
using synthetic vaults and simulated sends. PayPal itself has no payment operations.

## Font dependencies and license bundle — November 13, 2026

- System-font discovery moved to Fontique; egui continues to render with skrifa 0.44.
  Preferred families, weights and TTC indices are preserved.
- `ttf-parser`, `owned_ttf_parser`, `ab_glyph` and `fontdb` were removed from the entire
  lockfile. Wayland title bars use Crossfont/FreeType; the local Crossfont re-export
  only aligns the Fontconfig binding with Fontique.
- At that stage, 227 automated tests passed, three manual screenshot exports were
  ignored, and Clippy had no warnings. Sixteen German/French transfer, order,
  transaction and standing-order screenshots at 1100/1360 pixels were compared
  separately: before and after images were byte-identical on that macOS system.
- The macOS release build passed. In a Linux x86_64 container with Rust 1.99.1,
  `cargo check -p bankingcraft --locked --all-targets` passed, including Wayland
  decorations and UI-test dependencies. This was not an interactive Linux test.
- Cargo Audit reported no known vulnerabilities and three remaining unmaintained
  zbus-related packages: `zbus_names`, `zvariant` and `zvariant_derive`.

## Covered workflows

First-vault setup offers a checked-by-default checkbox for one local demo account
with sample transactions. `first_vault_offers_demo_by_default_and_saves_the_checkbox_choice`
checks both choices through the actual creation dialog, encrypted reopening, password
validation, filename changes and exclusion from subsequent vaults. The existing full
demo-bank option still adds both demo accounts and standing orders.

### Balances including pending transactions — November 14, 2026

For bank accounts, the primary display adds only pending transactions from the same
account and currency to the bank's booked balance. **Booked balance** stays visible
separately. A bank's available amount, which may include a credit facility, is not
used as a substitute. Daily closing balances and statistics use booked transactions.
PayPal is explicitly different: its API supplies available funds only, so its booked
balance is unavailable and pending amounts are not added a second time.

`view::amount_tests` covers debits, credits, repeated pending entries, missing balances,
separate currencies, group/global totals and the pending-to-booked transition without
double counting. `balance_labels_and_amounts_are_separate_and_visible_in_all_languages`
checks labels in Overview, Accounts and Transactions at 1100/1360 pixels in all four
languages. Synthetic views can be exported for inspection:

```sh
cargo test -p bankingcraft --locked render_balance_review -- --ignored --nocapture
```

### Historical workflow matrix — before the native migration

| Workflow | Cases covered | Tests |
|---|---|---|
| Bank connection and dialog | Synchronization, system ID, opening/closing/reopening dialogs, missing connections, offline demo | `client::business_flow_tests`, `jobs::business_tests` |
| Account discovery and refresh | IBAN enrichment, subaccounts, distinct bank connections, stable IDs, balances, group assignments and ordering | `business_tests`, `client::business_flow_tests`, BPD tests |
| Bank balances | HKSAL versions 5/6/7, debit/credit, available amount, account permissions, standard/proprietary credit-card balances | `client::business_flow_tests` |
| Current-account transactions | MT940/MT942, CAMT, pagination, pending entries, empty results versus missing data, missing/repeated continuation tokens | `client::business_flow_tests`, `business_data_tests` |
| Credit-card transactions | HKKKU/DKKKU, field positions, booking/value dates, signs, references, pending status, report balances, pagination, corrupt/incomplete responses | `credit_card::tests`, `client::credit_card_regressions` |
| Local merging | Repeated/overlapping retrievals, legitimate identical bookings, pending-to-booked changes, account-scoped replacement, manual categories | `business_tests` |
| Single-account refresh | Balance/transaction requests only for the selected account, no account discovery, other accounts/connections unchanged, separate outgoing-payment phase, demo and invalid IDs | `jobs::account_refresh_tests` |
| Group refresh | Only the selected group's accounts, one dialog per bank connection, multiple banks, ungrouped accounts, empty/invalid groups, unrelated orders unchanged | `jobs::account_refresh_tests` |
| Transaction navigation | Synchronization uses the current selection and stable ID; an invalid selection never starts a global refresh; Back returns to Accounts | `transactions_ui::tests` |
| Transfers | Amount/IBAN/text validation, standard and instant transfers, no fallback to standard transfers, no automatic retry after bank error/response loss | `client::business_flow_tests`, `business_data_tests`, `regression_tests` |
| Outgoing orders | Encrypted persistence/restart, selected accounts/connections only, all payments before retrieval, updated dialog state, individual immediate send, durable pre-send marker, no duplicates after response loss/crash/write failure, cancellation and expired dates | `jobs::outgoing_order_tests`, `payments::tests` |
| Recipient address book | Explicit checkbox opt-in, same IBAN separated by source account, name/IBAN validation, independent order snapshots, selection/account changes, checkbox reset, old vaults and connection removal | `payments::tests`, `payments_ui::tests` |
| Default action | Enter in the transfer form saves without contacting a bank; recipient selection fills name/IBAN/BIC; encrypted round trip of orders/address book | `payments_ui::tests` |
| Scheduled transfers | Missing/current date rejected, future execution date in payment document, order-ID handling, unsupported bank operation | `client::business_flow_tests` |
| Create standing order | Monthly/weekly, interval, final date, month-end rules, limits, placeholder date in payment document, TAN | `client::business_flow_tests`, `business_data_tests` |
| Retrieve standing orders | HKCDB 1/2, format negotiation, pagination, execution time/final date, invalid versions/formats, incomplete pages | `client::standing_regressions`, `client::business_flow_tests` |
| Delete standing order | Preserve original bank data/order ID, TAN, unsupported operation, missing local order | `client::business_flow_tests`, `jobs::business_tests` |
| Next execution | Leap years, short months, quarterly/fortnightly schedules, inclusive final date, month-end minus one/two days | `business_tests` |
| TAN and approval | Permitted methods, TAN follow-up without payment replay, cancellation, app approval/polling, invalid challenge, SCA for reads, PIN rejection | `client::business_flow_tests` |
| TAN display and card protocol | Matrix payloads/lengths, invalid flicker codes, USB BCD TAN, card status, APDU/TLV, DDV encryption/signature counters | `business_data_tests`, `regression_tests`, `cardreader` |
| RDH | Complete simulated RDH-7 dialog, bank keys, hash matching, signing/encryption/decryption, tampered/unsigned responses | `rdh_flow_test`, `rdh::tests`, `regression_tests` |
| Verification of Payee | Match/close match/no match/unavailable, complete bank notices, XML/native reports, payment/IBAN binding, cancellation before TAN, identical second submission, polling without replay, smart-card flow, unsupported/invalid replies | `vop::tests`, `client::business_flow_tests`, `payee_ui::tests` |
| Multiple vaults | Exclusive creation including symlinks, separate passwords/accounts, legacy default, last selection, corrupt selection file, cancel/wrong password, busy-operation lock, form/PIN/API-secret clearing, save failure during switch | `vaults::tests` |
| Vault storage | Encrypted save/open, fresh nonces, permissions, wrong password, tampering/truncation, failed file replacement | `business_tests` |
| Passwords and saved PINs | Password changes with secret re-encryption, rollback, corrupt secrets, vault binding, explicit opt-in, removal after bank rejection | `store::tests`, `business_tests`, `jobs::business_tests`, `paypal::tests` |
| Groups and account ordering | Create/rename/delete/assign, duplicate/invalid names, repeated assignment, forward/backward movement, invalid targets, persistence | `groups::tests`, `business_tests` |
| Group balances | Booked/pending amounts, separate currencies, partial totals, missing versus zero balances, available-only PayPal funds | `view::amount_tests`, `paypal::tests` |
| Transaction view | Combined account/date/category/multiword search, case folding, unknown dates, pending first, amount/date formatting, per-currency totals | `view::amount_tests`, `business_tests`, `paypal::tests` |
| Categories and analytics | Manual before learned before default rules, salary only for credits, month boundaries, exclusion of pending/undated/internal transfers, monthly series, EUR-only analytics | `business_tests`, `view::amount_tests`, `paypal::tests` |
| Account import | Repeatability, normalization, preserved configuration/groups, format/field/account validation, size limit, encrypted backup, no partial import | `account_import::tests` |
| CSV/CAMT export | Selection/order, invalid indices, special characters including CR, unknown dates, pending/debit/credit, references, CAMT re-import; PayPal available balance and non-IBAN identifiers | `business_tests`, `paypal::tests` |
| Remove bank connection | Remove associated accounts, transactions, standing orders and group assignments; preserve other connections | `business_tests` |
| Bank search and profiles | Common banks/search terms, verified host updates, retained newer URLs and whitespace handling | `banks::tests` |
| PayPal retrieval | Signature credentials, read-only endpoints, pagination, errors, net amounts/fees, currency scopes, stable IDs, credential encryption and available-balance semantics | `paypal::client::tests`, `paypal::tests` |
| Security | Incomplete TAN approval, debtor account, HTTPS targets, parser/XML/image limits, bank keys, DDV envelope/padding, RDH-10 vector, CSV formulas, private files/symlinks | `security_tests`, `client::business_flow_tests`, `rdh::tests`, `bridge::image_security_tests`, `private_file::tests`, `business_tests` |
| Window restoration | Position/logical size, repeated saves, invalid/oversized settings, negative coordinates, Retina scaling, disconnected monitor | `window_state::tests` |
| Appearance | First-run system theme, missing/invalid/oversized settings, repeated changes and persistence of all three modes, write failures, return to system theme | `appearance::tests` |
| RDH card PIN | ASCII PC/SC reference vector without padding, exact software-PIN length, FPIN2 length nibble/padding, access-PIN selection only, unknown/missing metadata, no second attempt after failure/cancel/transport loss, success cache, retry counter and reader responses | `cardreader::rdh::tests` |

## Localization

Language tests cover German, English, French and Spanish, regional system languages,
English fallback, missing/invalid preference files, persistence/restoration and write
failures. Every catalog translation must preserve format placeholders. Formatting tests
cover Unicode, named/positional values and language-independent cancellation handling.

A UI test loads all four embedded translations and refreshes the view models while
preserving category IDs, filters, account/group names, bank text and form drafts.
Tests use synthetic data and never modify production preferences.

## Account names

The Accounts page supports independent group disclosure and drag-and-drop ordering.
`grouped_accounts_drag_between_rows_collapsed_empty_and_ungrouped_targets_atomically`
exercises pointer gestures at 1100/1360 pixels, encrypted save/reopen, cross-group
moves, cancellation and save failure. It also checks disclosure state after refresh,
navigation, rename and vault changes, and that account actions remain clickable.
`group_drops_validate_before_editing_and_preserve_unrelated_accounts` checks invalid
destinations and the relative order of unrelated accounts. The visual exporter below
also renders a collapsed group.

`accounts_ui::tests` covers local aliases, unchanged bank-provided account data,
refresh and old vault formats, encrypted persistence/reopening, cancel/reset and
rollback after save failure. View models preserve account selection. Drag-and-drop
is tested with actually wrapped rows, after reordering and resizing, in both directions.

For an offline visual check of Overview, Accounts and the rename dialog:

```sh
cargo test -p bankingcraft --locked render_account_names -- --ignored
```

The exporter uses synthetic accounts with long names and writes German/French views
at 1100/1360 pixels to `bankingcraft-egui-account-name-review` in the temporary directory.
Inspection on November 13 confirmed visible names, appropriate row heights and readable
actions/dialogs. The export also includes DDV/RDH setup forms: reader, card-record and
read-card controls are vertically centered without overlap, with notes on their own row.

## English demo screenshots

`view::overview::tests` checks independent group filters on the four overview tiles:
groups spanning bank connections, ungrouped accounts, empty groups, filtering before
row limits, monthly/category totals excluding pending entries and internal transfers,
group rename/reorder/delete, account assignment, and language/vault changes. Global
totals, other tiles, the complete standing-order list and vault data remain unchanged.
The visual exporter covers the overview at 1100/1360 pixels. `render_payment_pages`
also covers the standing-order form's vertically centered schedule/date row in
German and French.

The five README views use the real egui pages and fictional English demo data:

```sh
cargo test -p bankingcraft --locked export_english_showcase -- --ignored
```

The exporter writes Overview, Accounts, Transactions, Transfers and Reports PNGs to
`docs/screenshots`. It never opens an existing vault, reads a local product ID or
contacts a bank. Optionally, `BANKINGCRAFT_DEMO_VAULT` (a new path outside the repository)
and `BANKINGCRAFT_DEMO_PASSWORD` create a separate encrypted demo vault. Existing files
are never overwritten. Without those variables, only images are generated; demo dates
are relative to the day of execution.

## egui/eframe 0.36

The UI uses `egui_kittest` through the actual `eframe::App` entry point. Interaction
tests exercise Enter in the transfer form, account navigation, group filters and
drag-and-drop. Layout tests cover four languages at 1100/1360 pixels: standing-order
fields stay aligned and long account names do not widen the transaction filter.
TAN dialogs keep Cancel and Approve reachable in small windows with long bank notices
and maximum flicker size. Selecting a different vault clears password drafts.
Dispatcher tests cover UI-thread boundaries, event order, reentrant callbacks and timers.

English README images use the same UI functions through the offscreen renderer and
never read production preferences. The native build uses OpenGL; text antialiasing
can differ from the former renderer.

After the November 13 migration, 213 regular workspace tests and Clippy passed.
The three separate screenshot exporters also passed. English demo pages were inspected
in both themes; long German/French names and payment forms were checked at two widths.
The release build was installed as an ad-hoc-signed macOS app and started, preserving
window size, German language and the existing vault selection. The unlock screen was
checked with the native OpenGL renderer. No production retrieval or payment was triggered.

## Limitations and visual inspection

For reproducible offline inspection of transfer forms and the outgoing-order list:

```sh
cargo test -p bankingcraft --locked render_payment_pages -- --ignored
```

This also covers Transactions with Back to Accounts and the VoP result dialog with
long notices in a narrow window. Only synthetic data is rendered to PNG files in
`bankingcraft-egui-payment-review` in the temporary directory. German/French layouts
are checked at 1100/1360 pixels. This explicit exporter is ignored by the regular
suite; its separate run and inspection passed on November 13. The checkbox, both
transfer actions, account-specific address book and all order states were readable
in the dark theme without clipped labels.

Tests cover business behavior and protocol flows, not every line of code. Simulator
success does not establish bank certification or hardware compatibility. Tests never
send real payments. Historical no-reader checks below preceded the later confirmed
VR Bank Nord RDH-7 retrieval.

### Historical native checks before the egui migration

These checks do not replace inspection of the current renderer. The installed macOS
app was tested with vault unlocking, pending transactions, category chips/selection
and compact rows. Status/category chip centers and their labels were vertically aligned.
Postbank credit-card communication was separately tested with read-only retrieval.

On November 13, appearance was checked in the native app: no preference file selected
the dark system theme; switching between light/dark worked; light mode survived a full
quit/restart despite a dark system setting. System mode was restored afterward.
Overview, Transactions, Transfers and Settings were inspected in dark mode. The macOS
system theme itself was not changed.

Localization was also checked in the rebuilt app: without a language preference, it
used the German system language. French, Spanish and English took effect immediately.
Settings and French transfer forms were inspected for clipping. Spanish Transactions
showed translated categories, date headings and pending status while preserving bank
text. English survived a full restart on the unlock screen and overview. The app was
then returned to system language (German). These UI checks triggered no bank request
or payment.
