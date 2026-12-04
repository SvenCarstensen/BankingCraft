# Previous release notes

## BankingCraft 0.2.4

Version 0.2.4 fixes long SEPA payment references and closes the approval dialog
automatically after a successful operation. It remains an **early-alpha release
for evaluation and development**.

### Payment references

- Accept up to 140 characters in the SEPA payment reference, including a single
  line longer than 35 characters. Standard, instant and scheduled transfers and
  standing orders use the corrected SEPA limit.
- Preserve long references without truncation or inserted spaces and line breaks.
  Umlauts count as characters; spaces, punctuation and existing line breaks count
  toward the total. Other, stricter limits remain enforced.
- Keep comparison signs in bank error messages: `39>35` is no longer displayed
  as the misleading `3935`.

### Approval dialogs and local builds

- Close the waiting dialog after confirmed success and successful local saving,
  and show the result as a notification in the application.
- Keep rejected, cancelled and uncertain outcomes visible. Confirmed instant
  execution does not trigger an additional status query; pending payments retain
  the existing bounded status-query flow and protection against resubmission.
- Show the application version on the vault-opening screen and support complete
  local Debug builds of both the app and its native banking runtime.

### Downloads and upgrading

The lockfile updates `pin-project-lite` from the withdrawn 0.2.17 release to
0.2.19 so the required dependency audit passes without suppressing the warning.

Existing encrypted vaults remain compatible; this update adds no vault migration.
Existing bank connections and stored payment references are retained.

- **macOS:** open `BankingCraft-0.2.4-macos-aarch64.dmg` on an Apple Silicon Mac and
  drag BankingCraft to Applications. The app and DMG are Developer ID signed and
  Apple notarized, with stapled tickets. The authorized signer remains
  **Sven Carstensen (Y322FFQ9N6)**; AppCreation GmbH remains the publisher.
- **Windows:** run the x64 installer or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and launch it from a graphical desktop.
  It requires glibc 2.35 or newer; use `--appimage-extract-and-run` without FUSE.
- Matching source with locked Rust dependencies, license notices and `SHA256SUMS.txt`
  accompany the packages. The existing
  [0.1.0 Intel Mac download](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0)
  remains unchanged.

### Validation

Local preparation passed 207 workspace tests (8 explicitly ignored tests), Clippy
with warnings treated as errors, a Debug build, 25 release-tooling tests and the
native offline regressions.
Payment tests cover lengths from 0 to 141, umlauts, spaces and punctuation, a
39-character reference through the adapter, and exact 140-character references
in all nine standard/instant/scheduled payment XML and format combinations.
UI and IPC tests verify automatic dialog closure on success, retained error and
cancellation results, and no status query after confirmed execution.
Tests use synthetic data; no live payment was performed for this change.

Publication requires successful GitHub-hosted Linux, Windows and macOS builds,
license checks, workspace tests, Clippy, native offline validation and packaged
startup checks. The macOS packages additionally require signature verification,
notarization, stapled tickets and Gatekeeper acceptance.

See [installation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.4/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.4/docs/testing.md),
[earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.4/docs/release-history.md)
and the existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.4/README.md#development-status-and-known-limitations).

## 0.2.3

Version 0.2.3 keeps transfer history focused on orders that are still open,
failed or have an uncertain result. It remains an **early-alpha release for
evaluation and development**.

### Transfer history

- Hide successfully transmitted orders, including their earlier saved and failed
  history entries. A successful bank status query also removes the resolved order
  from the visible history.
- Keep saved drafts, failed, cancelled, interrupted and unresolved transfers
  visible. Successfully saving a draft does not count as sending it to the bank.
- Apply the same visibility rules after reopening a vault and when searching,
  sorting or filtering. Previously imported accepted transfers are hidden too.
- Close an open history detail when its order is confirmed as sent. Completed
  immediate-transfer progress entries are hidden along with accepted orders.
- Preserve the encrypted order and activity records. Other activities remain
  visible, and the change does not submit or retry payments.

### Downloads and upgrading

Existing encrypted vaults remain compatible; this update adds no vault migration.
Account synchronization, instant-payment and scheduled-transfer behavior are retained.

- **macOS:** open `BankingCraft-0.2.3-macos-aarch64.dmg` on an Apple Silicon Mac and
  drag BankingCraft to Applications. The app and DMG are Developer ID signed and
  Apple notarized, with stapled tickets. The authorized signer remains
  **Sven Carstensen (Y322FFQ9N6)**; AppCreation GmbH remains the publisher.
- **Windows:** run the x64 installer or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and launch it from a graphical desktop.
  It requires glibc 2.35 or newer; use `--appimage-extract-and-run` without FUSE.
- Matching source with locked Rust dependencies, license notices and `SHA256SUMS.txt`
  accompany the packages. The existing
  [0.1.0 Intel Mac download](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0)
  remains unchanged.

### Validation

Local preparation passed 205 workspace tests (8 explicitly ignored tests), Clippy
with warnings treated as errors, a Debug build and 25 release-tooling tests. The dependency audit
passed with the existing unmaintained-package warnings.

Regression coverage checks mixed transfer results, encrypted vault reopening,
acceptance discovered by status queries, earlier snapshots of accepted orders,
legacy history and closing the detail dialog after acceptance. Tests use synthetic
data; no live bank retrieval or payment was performed for this change.

Publication requires successful GitHub-hosted Linux, Windows and macOS builds,
license checks, workspace tests, Clippy, native offline validation and packaged
startup checks. The macOS packages additionally require signature verification,
notarization, stapled tickets and Gatekeeper acceptance.

See [installation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.3/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.3/docs/testing.md),
[earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.3/docs/release-history.md)
and the existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.3/README.md#development-status-and-known-limitations).

## 0.2.2

Version 0.2.2 makes account synchronization visible in the retrieval dialog and
refreshes account views while synchronization is still running. It remains an
**early-alpha release for evaluation and development**.

### Account synchronization

- List each account with its display name, IBAN or account number and retrieval
  status, including VR Bank Nord chip-card connections. The dialog shows completed,
  waiting and unavailable accounts, as well as results with notices.
- Keep individual accounts visible during shared card-account requests. Existing
  batch requests and approval handling are preserved.
- Update background balances, transactions, totals and synchronization timestamps
  as account results are applied, without waiting for the entire synchronization
  dialog to close.
- Discard queued account updates after a vault lock or session change. Clear the
  progress list when a job finishes or switches to another bank connection.
- Support the progress labels in German, English, French and Spanish, with a
  scrollable account list in both light and dark themes.

### Downloads and upgrading

The URL parser is updated to `url` 2.5.9, which fixes a stack overflow when
resolving the origin of deeply nested `blob:` URLs
([RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592)).
The dependency audit is checked before publication.

Existing encrypted vaults remain compatible; this update adds no vault migration.
The instant-payment and scheduled-transfer behavior from 0.2.1 is retained.

- **macOS:** open `BankingCraft-0.2.2-macos-aarch64.dmg` on an Apple Silicon Mac and
  drag BankingCraft to Applications. The app and DMG are Developer ID signed and
  Apple notarized, with stapled tickets. The authorized signer remains
  **Sven Carstensen (Y322FFQ9N6)**; AppCreation GmbH remains the publisher.
- **Windows:** run the x64 installer or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and launch it from a graphical desktop.
  It requires glibc 2.35 or newer; use `--appimage-extract-and-run` without FUSE.
- Matching source with locked Rust dependencies, license notices and `SHA256SUMS.txt`
  accompany the packages. The existing
  [0.1.0 Intel Mac download](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0)
  remains unchanged.

### Validation

Local preparation passed 204 workspace tests (8 explicitly ignored tests), Clippy
with warnings treated as errors and a Debug build. Focused regressions cover account
progress and background updates for full and scoped retrievals, shared card-account
requests and invalidation after locking or changing sessions. The dialog layout was
checked in light and dark themes. Tests use synthetic accounts; no live bank retrieval
or payment was performed for this change.

Publication requires successful GitHub-hosted Linux, Windows and macOS builds,
license checks, workspace tests, Clippy, native offline validation and packaged
startup checks. The macOS packages additionally require signature verification,
notarization, stapled tickets and Gatekeeper acceptance.

See [installation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.2/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.2/docs/testing.md),
[earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.2/docs/release-history.md)
and the existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.2/README.md#development-status-and-known-limitations).

## 0.2.1

Version 0.2.1 fixes the FinTS implementation behind the instant-transfer switch and
adds the missing scheduled-transfer operation. It remains an **early-alpha release
for evaluation and development**. The new payment paths have been verified with
synthetic data only; no real payment was submitted for this release's tests.

### Instant transfers

- Submit an instant transfer through HKIPZ 1/2 with `INST` in the payment XML.
  Previously, the switch changed an AqBanking subtype while the backend still
  selected a standard SEPA transfer. There is now no fallback or permitted
  conversion from instant to standard SEPA.
- Negotiate the bank's supported payment format and require the account's payment,
  status-query and recipient-verification capabilities. Continue to use the existing
  VoP and BestSign approval flow.
- Distinguish completed, pending, rejected and unknown outcomes. Persist the bank
  reference and earliest next query time inside the encrypted payment order before
  querying status. Bank waiting intervals and a bounded number of HKIPS requests
  prevent unbounded polling; status queries never send a second payment.
- Add **Status prüfen / Check status** to unresolved instant orders. Resume by the
  saved reference after restarting, including when the execution report arrived
  but the worker's final acknowledgement was lost. Cancellation, response loss and
  persistence failures leave orders protected against automatic resubmission.

### Scheduled transfers

- Implement the previously missing HKCSE operation and its HICSE/HICSES responses
  in the pinned AqBanking backend.
- Preserve the requested future execution date in the payment document and enforce
  both bank-supplied lead-time bounds before dispatch.
- Report bank acceptance for later execution separately from settlement. Rejections
  do not become success, and bank notices such as a changed bank-business-day date
  remain in the acceptance message.
- Enable instant and scheduled choices only when the selected account advertises
  the necessary capabilities. A template never silently changes its payment type.

### Downloads and upgrading

- Synchronize the bank connection after upgrading to refresh payment capabilities.
  Verify older uncertain orders against the bank's records instead of submitting
  them again. A previously stored order without a bank reference cannot acquire
  that reference retrospectively from this update.
- Existing encrypted vaults remain readable; encryption, filename and key derivation
  are unchanged. Keep a backup and avoid saving an updated vault with an older app,
  which can discard the new instant-payment status metadata.
- **macOS:** open `BankingCraft-0.2.1-macos-aarch64.dmg` on an Apple Silicon Mac and
  drag BankingCraft to Applications. The app and DMG are Developer ID signed and
  Apple notarized, with stapled tickets. The authorized signer remains
  **Sven Carstensen (Y322FFQ9N6)**; AppCreation GmbH remains the publisher.
- **Windows:** run the x64 installer or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and launch it from a graphical desktop.
  It requires glibc 2.35 or newer; use `--appimage-extract-and-run` without FUSE.
- Matching source with locked Rust dependencies, license notices and `SHA256SUMS.txt`
  accompany the five packages. There is no new Intel Mac package; the existing
  [0.1.0 Intel download](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0)
  remains unchanged.

See [payment implementation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.1/docs/instant-payments.md),
[installation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.1/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.1/docs/testing.md)
and [earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.1/docs/release-history.md).

### Validation and limitations

Local preparation passed 202 workspace tests (8 ignored), Clippy, a Debug build,
25 release-tooling tests and native offline checks. The payment harness verifies
nine XML variants, FinTS messages, bank capabilities, date boundaries and response
handling using the actual patched backend. It prevents network connections and
substitutes the sending step. Existing VoP/BestSign regressions remain enabled.
The Linux payment tests also exposed upstream temporary-object leaks in SEPA export and
format selection; the bundled AqBanking patch corrects their ownership cleanup.

Publication requires all three GitHub-hosted platform builds, license checks,
workspace tests, Clippy, native runtime validation and package startup checks to
pass. macOS additionally requires signature verification, notarization, stapled
tickets and Gatekeeper acceptance. The new instant and scheduled paths have no
live-bank acceptance or settlement evidence. Earlier user-reported Postbank transfer
acceptance does not validate these new paths. Existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.1/README.md#development-status-and-known-limitations)
continue to apply.

## 0.2.0

Version 0.2.0 improves Postbank BestSign approvals and chip-card synchronization, adds
searchable activity history and transfer templates, and signals reader input and sync
completion with macOS notifications. It remains an **early-alpha release for evaluation
and development**.

### Payments and BestSign

- Select Postbank BestSign push from the bank's supported methods and repair a legacy
  method selection where the bank provides the current push method.
- Automatically check an outstanding BestSign approval when the bank advertises polling,
  using its waiting intervals and attempt limit. Show progress and the result in the same
  dialog. Status checks never submit the transfer again.
- Omit the extra Postbank recipient-verification dialog only when every submitted payee
  has a complete positive match. Missing, incomplete or mismatching results still prompt.
- Fix AqBanking's cleanup of recipient-verification results, including all owned recipient
  strings, with Linux leak-detection coverage.
- Remove bank-accepted orders from the pending order list, including older sent orders.
  Preserve durable submission records and history; uncertain or failed orders remain
  visible for review and are not retried automatically.
- Save named transfer templates per account, including recipient, amount and payment
  reference. Loading a template or repeating a history entry prepares a new draft for
  review and authorization, without reusing its previous execution date or payment ID.

### Synchronization and reader input

- Batch supported balance and transaction requests for up to 16 accounts per chip-card
  connection, retaining each account's date range and capabilities. Reuse the card session
  while AqBanking controls signatures, message limits and pagination.
- Show a dedicated reader PIN dialog with a 30-second countdown. If the reader has not
  reported completed entry by the deadline, stop the worker and synchronization without
  retrying. The PIN is entered only on the reader.
- On macOS, send a local notification with a quiet bundled chime when synchronization
  finishes or reader input is needed. Respect notification permission and sound settings,
  avoid repeated countdown alerts and clear completed reader prompts. Notifications
  contain no account or payment details. Windows and Linux retain in-app prompts.

### History and interface

- Record bank jobs, payment outcomes, local changes, imports/exports and session actions
  in the encrypted vault. Search entries, filter by message type and sort by type or time.
- Wrap history text fully without truncation, including long action titles and transfer
  details. Clicking a transfer offers a reviewed repeat workflow.
- Import existing accepted orders into history with an explicit note when the original
  confirmation time is unknown; other actions from before this version cannot be recovered.
- Use **Konten synchronisieren** consistently in German and **Synchronize accounts** in
  English, including older history labels. Update French and Spanish translations as well.

### FinTS identity and local development

Normal builds use BankingCraft's own 25-character registration exclusively in HKVVB's
product-designation field. Legacy vault settings cannot replace it; activation may still
vary by bank. Temporary machine-local test configuration is not included in the release.

Local development builds remain Debug builds without Developer ID signing, notarization
or Apple uploads. Explicitly requested public releases use the existing signed GitHub
Actions distribution pipeline.

### Downloads and upgrading

- **macOS:** open `BankingCraft-0.2.0-macos-aarch64.dmg` on an Apple Silicon Mac and drag
  BankingCraft to Applications. The app and DMG are Developer ID signed and Apple notarized,
  with stapled tickets. The authorized signer is **Sven Carstensen (Y322FFQ9N6)**;
  AppCreation GmbH remains the publisher. This release has no Intel Mac package.
- **Windows:** run the x64 `setup.exe`, or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and run it from a graphical desktop.
  It requires glibc 2.35 or newer; use `--appimage-extract-and-run` if FUSE is unavailable.
- Existing vaults can be opened with 0.2.0. The encryption format, filename and key
  derivation are unchanged. History and templates are new encrypted data; older versions
  do not understand these fields, so avoid saving an updated vault with an older app.
- Matching source with locked Rust dependency sources, license notices and
  `SHA256SUMS.txt` accompany the five downloadable packages.

See [installation and verification](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.0/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.0/docs/testing.md)
and [earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.0/docs/release-history.md).

### Validation and limitations

Publication requires all three GitHub-hosted platform builds to pass license checks,
workspace tests, Clippy, native runtime validation and packaged startup checks. macOS
also requires signature verification, notarization, stapled tickets and Gatekeeper acceptance.
Automated tests use synthetic data and do not contact a bank or submit a real payment.

Local testing includes user-reported acceptance of a Postbank transfer and earlier Postbank
and VR Bank account retrieval. This is not independent confirmation of settlement or broad
bank/reader compatibility. The batched VR Bank speed improvement has been verified through
reduced synthetic dispatch counts, not a measured live-bank timing comparison. PayPal remains
experimental. The [alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.0/README.md#development-status-and-known-limitations)
continue to apply.

## 0.1.1

Version 0.1.1 improves release reliability and makes Apple Silicon the sole macOS
release target. Application features and the encrypted vault format are unchanged
from 0.1.0. This remains an **early-alpha release for evaluation and development**.

### Changes since 0.1.0

- Publish completed releases as regular GitHub releases marked **Latest**, with the
  prerelease flag disabled. Publication still waits for every required package check.
- Retry recognized temporary Apple network errors during credential validation,
  timestamp signing, notarization status requests and ticket stapling. Authentication
  failures, invalid signatures and Apple rejections still fail the build.
- Save each notarization submission ID and poll that submission after network errors.
  An ambiguous upload is not automatically repeated, preventing duplicate submissions.
- Automatically retry confirmed GitHub-hosted runner allocation failures up to twice.
  Application/test failures and manually cancelled runs are not automatically retried.
- Build macOS downloads for **Apple Silicon (ARM64) only**. The existing
  [0.1.0 Intel download](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0)
  remains available unchanged; 0.1.1 has no Intel Mac package.

### Downloads and upgrading

- **macOS:** open the `macos-aarch64.dmg` and drag BankingCraft to Applications.
  The app and DMG are Developer ID signed and Apple notarized, with stapled tickets.
  The authorized signer is **Sven Carstensen (Y322FFQ9N6)**; AppCreation GmbH remains
  the app's publisher.
- **Windows:** run the x64 `setup.exe`, or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and run it from a graphical desktop.
  It requires glibc 2.35 or newer. If FUSE is unavailable, use `--appimage-extract-and-run`.
- Existing vaults remain compatible. The vault format, filename and key derivation
  have not changed. Reader access still requires the platform's PC/SC service and drivers.
- Matching source with locked Rust dependency sources, license notices and
  `SHA256SUMS.txt` accompany the five downloadable packages.

See [installation and signature verification](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.1/docs/releases.md),
[Apple signing and retry policy](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.1/docs/apple-signing.md)
and [earlier release notes](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.1/docs/release-history.md).

### Validation and limitations

Release jobs run license checks, workspace tests, Clippy, native runtime tests and
packaged startup checks. macOS publication additionally requires strict signature
verification, Apple notarization, stapled tickets and Gatekeeper acceptance.
All release binaries are built on GitHub-hosted runners; a local build service is not
configured. Automated checks use synthetic data and do not contact a bank.

FinTS product registration is pending, PayPal retrieval remains experimental, and
**real payment submission remains unvalidated**. The existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.1/README.md#development-status-and-known-limitations)
and platform/bank validation boundaries continue to apply.

## 0.1.0

Version 0.1.0 brings the AqBanking/Libchipcard banking backend, category management and
Developer ID signed, Apple-notarized macOS downloads. It remains an **early-alpha release
for evaluation and development**.

### Signed desktop packages

- macOS apps and DMGs for both Apple Silicon and Intel are signed with
  **Developer ID Application: Sven Carstensen (Y322FFQ9N6)**, the authorized personal
  Apple account. AppCreation GmbH remains the app's publisher.
- Both the app and DMG are notarized by Apple and carry stapled tickets. The pipeline
  verifies every embedded native signature, hardened runtime, the configured team,
  Gatekeeper acceptance and startup from the final DMG before publication.
- Linux AppImage and Windows installer/portable ZIP builds use the corrected native
  runtime packaging. Windows uses MSYS2 UCRT64 and a complete bundled runtime;
  installation, application startup and uninstallation are tested on GitHub Actions.
- Native CI fixes cover library exports, runtime lookup, pkg-config ordering and three
  temporary-object memory leaks. Unix sanitizer checks remain enabled.

### Banking backend and retrieval

- Use AqBanking 6.9.2, Gwenhywfar 5.14.3 and Libchipcard 5.1.6 for FinTS/HBCI and card
  operations, with native configuration stored only in the encrypted vault.
- Repair automatic card-context selection for imported RDH accesses and reuse one
  card session during account, balance and transaction refresh. Cancellation, vault
  locking and failed card reads stop that session.
- Correct Postbank account capabilities, CAMT imports and credit-card retrieval.
  Synchronization shows the current account and operation.
- Use neutral account-import wording and remove the old import suffix from access
  names while preserving bank identity, account history and native state.
- Keep securities depots visible without treating their absent balance as a missing
  cash balance in group or overall summaries.

### Interface improvements

- Manage categories on a dedicated sidebar page below Bank connections. Create,
  rename or delete built-in and custom categories per vault. Renaming preserves
  assignments and automatic matching; deletion redirects them to a chosen replacement.
  Changes are saved atomically in the encrypted vault.
- Align adjacent overview cards to the taller content after filtering or resizing.
- Place Lock vault last in the sidebar, with a lock icon and consistent hover styling.
- Show the total number of payment-order entries in the navigation badge, including
  sent orders and orders requiring review; hide the badge when the list is empty.

### Downloads and upgrading

- **macOS:** choose `aarch64` for Apple Silicon or `x86_64` for Intel, open the DMG and
  drag BankingCraft to Applications. Version 0.1.0 is the first Developer ID signed
  and notarized release; the older 0.0.10 downloads are unchanged.
- **Windows:** run the x64 `setup.exe`, or extract the complete portable ZIP.
  Windows packages are not Authenticode signed.
- **Linux:** make the x64 AppImage executable and run it from a graphical desktop.
  It requires glibc 2.35 or newer. If FUSE is unavailable, use `--appimage-extract-and-run`.
- Existing vaults remain compatible; the vault format, filename and key derivation
  have not changed. Reader access still requires the platform's PC/SC service and
  compatible drivers.
- The release includes matching source with locked Rust dependency sources, license
  notices and `SHA256SUMS.txt` for all six downloadable packages.

See [installation and signature verification](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.0/docs/releases.md),
[Apple signing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.0/docs/apple-signing.md)
and [earlier release notes](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.0/docs/release-history.md).

### Validation and limitations

Release jobs run license checks, workspace tests, Clippy, native runtime tests and
packaged startup checks. These automated checks use synthetic data and do not contact a bank.
The validated pre-release pipeline is documented in
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.0/docs/testing.md).

Live account, balance and transaction retrieval was exercised on macOS with Postbank
PIN/TAN and a VR Bank Nord RDH card; the latter used one cyberJack PIN entry.
Other banks, operating systems and card/reader combinations require separate validation.
FinTS product registration is pending, PayPal retrieval remains experimental, and
**real payment submission remains unvalidated**. See the
[README limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.1.0/README.md#development-status-and-known-limitations).

## 0.0.10

BankingCraft 0.0.10 includes the local interface improvements that were not part of 0.0.9.

- Drag accounts to reorder them or move them between groups, including collapsed and empty
  groups. Dragging near the viewport edge scrolls the list; Escape cancels a drag.
- Collapse and expand account groups independently, retaining their state within each vault
  while navigating, refreshing or renaming groups.
- Highlight negative balances separately for each currency and for booked balances.
- Clear input fields with an inline button, with improved vertical text alignment.
- Optionally add one fictional demo account with sample transactions when creating the first
  vault. The checkbox is enabled by default and can be cleared; subsequent vaults start empty.
- Include translations and regression tests for group dragging, cancellation, encrypted
  persistence and first-vault setup.

Downloads:

- Linux x64 AppImage.
- Windows x64 EXE installer and a portable ZIP containing the executable and runtime libraries.
- Separate macOS DMGs for Apple Silicon and Intel.
- Matching source archive including the locked Rust dependency sources.
- SHA-256 checksums and bundled license notices.

All binaries are built on GitHub Actions. Release jobs run workspace tests, Clippy,
license checks and packaged startup checks; Windows also checks installation and uninstallation.

This is an early alpha for evaluation. FinTS product registration is pending and real payment
submission remains unvalidated. See the README for the tested banks and other limitations.
The macOS apps are ad-hoc signed but not notarized; Windows packages are not Authenticode signed.

For macOS, choose `aarch64` for Apple Silicon or `x86_64` for Intel and drag the app to Applications.
For Windows, choose `setup.exe` to install or extract the complete portable ZIP.
For Linux, make the AppImage executable; glibc 2.35 or newer and a graphical desktop are required.
If FUSE is unavailable, use `--appimage-extract-and-run`. Smart-card readers require the platform's
PC/SC service and compatible drivers.
