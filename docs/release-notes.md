# BankingCraft 0.2.3

Version 0.2.3 keeps transfer history focused on orders that are still open,
failed or have an uncertain result. It remains an **early-alpha release for
evaluation and development**.

## Transfer history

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

## Downloads and upgrading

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

## Validation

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
