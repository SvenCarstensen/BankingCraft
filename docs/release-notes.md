# BankingCraft 0.2.4

Version 0.2.4 fixes long SEPA payment references and closes the approval dialog
automatically after a successful operation. It remains an **early-alpha release
for evaluation and development**.

## Payment references

- Accept up to 140 characters in the SEPA payment reference, including a single
  line longer than 35 characters. Standard, instant and scheduled transfers and
  standing orders use the corrected SEPA limit.
- Preserve long references without truncation or inserted spaces and line breaks.
  Umlauts count as characters; spaces, punctuation and existing line breaks count
  toward the total. Other, stricter limits remain enforced.
- Keep comparison signs in bank error messages: `39>35` is no longer displayed
  as the misleading `3935`.

## Approval dialogs and local builds

- Close the waiting dialog after confirmed success and successful local saving,
  and show the result as a notification in the application.
- Keep rejected, cancelled and uncertain outcomes visible. Confirmed instant
  execution does not trigger an additional status query; pending payments retain
  the existing bounded status-query flow and protection against resubmission.
- Show the application version on the vault-opening screen and support complete
  local Debug builds of both the app and its native banking runtime.

## Downloads and upgrading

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

## Validation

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
