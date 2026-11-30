# BankingCraft 0.2.2

Version 0.2.2 makes account synchronization visible in the retrieval dialog and
refreshes account views while synchronization is still running. It remains an
**early-alpha release for evaluation and development**.

## Account synchronization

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

## Downloads and upgrading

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

## Validation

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
