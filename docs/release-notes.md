# BankingCraft 0.2.5 (unreleased)

Version 0.2.5 adds transaction date filters, PDF export and a shared, remembered
export folder. It remains an **early-alpha release for evaluation and development**.

## Transaction filters

- Select the complete last calendar month, the month before that, or a custom
  date range with inclusive start and end dates.
- Show All as the first option and select it when opening the transaction page
  or switching accounts. The existing 30-day, 90-day and current-year filters
  remain available.
- Validate custom dates, clear details excluded by the current filters, and show
  day totals for bounded historical ranges instead of a current account balance.

## PDF, CSV and camt.052 exports

- Export the currently filtered transaction list as a readable, searchable PDF,
  with account and filter information, currency totals and page numbers.
- Preserve long references and Unicode text; long reports continue across pages.
  Pending transactions are labelled and excluded from income/expense totals.
- Missing glyphs never abort the export: use bundled fallback fonts and bitmap
  emoji support, or show an explicit Unicode code such as `[U+0378]` with an
  explanatory note. Reflow these labels before paginating the report.
- Choose the filename and destination in the native save dialog for PDF, CSV and
  camt.052 XML. Existing files use the system's replacement confirmation.
- Reuse the last selected export folder across all three formats and after an
  app restart. Cancelling leaves the previous folder unchanged. An unavailable
  folder falls back to Downloads or the home folder.
- Keep CSV quoting, formula protection and camt.052 transaction content intact.

## Downloads and upgrading

Existing encrypted vaults remain compatible; this update adds no vault migration.
Existing bank connections, transactions and stored payment references are retained.
The shared export folder is a separate local preference containing only a directory path.

- **macOS:** open `BankingCraft-0.2.5-macos-aarch64.dmg` on an Apple Silicon Mac and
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

## Validation

Local checks passed 216 workspace tests (8 explicitly ignored tests), Clippy with
warnings treated as errors, a Debug build and 25 release-tooling tests. The
RustSec audit passed with the four existing unmaintained-package warnings.

Local preparation uses synthetic transaction data to check calendar boundaries,
All defaults, selected-row export, readable multi-page PDFs, custom filenames,
replacement of exports, and persistence of the shared export folder. PDF pages
were rendered and their extracted text checked for transaction order, Unicode,
complete long references and currency totals. No live bank retrieval or payment
was performed for this change.

Publication requires successful GitHub-hosted Linux, Windows and macOS builds,
license checks, workspace tests, Clippy, native offline validation and packaged
startup checks. The macOS packages additionally require signature verification,
notarization, stapled tickets and Gatekeeper acceptance.

See [installation](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.5/docs/releases.md),
[testing](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.5/docs/testing.md),
[earlier releases](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.5/docs/release-history.md)
and the existing
[alpha limitations](https://github.com/SvenCarstensen/BankingCraft/blob/v0.2.5/README.md#development-status-and-known-limitations).
