# Desktop releases

The [Release packages workflow](https://github.com/SvenCarstensen/BankingCraft/actions/workflows/release.yml)
builds the application on GitHub-hosted runners. Local machines are not used to compile release binaries.
All three native builds must pass the license check, workspace tests, Clippy and package startup checks
before a tagged release can be published. No bank credentials or local FinTS test configuration are used.

Starting with version 0.1.1, macOS releases target **Apple Silicon (ARM64) only**.
The release matrix and asset verification no longer build or require an Intel DMG. Existing version 0.1.0 downloads,
including its Intel package and checksums, remain available unchanged.

## Downloads and installation

Get [version 0.2.5](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.2.5)
from GitHub Releases. It is an early-alpha release for evaluation.
The filenames below use `VERSION=0.2.5`; choose the package for your operating system and CPU.

| Asset | Target and installation |
| --- | --- |
| `BankingCraft-VERSION-linux-x86_64.AppImage` | x64 Linux, built on Ubuntu 22.04 (glibc 2.35 or newer). Mark executable and launch from a graphical desktop. |
| `BankingCraft-VERSION-windows-x86_64-setup.exe` | Windows 10/11 x64. Per-user installer with Start menu entry, optional desktop shortcut and uninstaller; no administrator rights required. |
| `BankingCraft-VERSION-windows-x86_64-portable.zip` | Windows x64 executable, runtime libraries and notices. Extract the entire folder and run `BankingCraft.exe`. |
| `BankingCraft-VERSION-macos-aarch64.dmg` | Apple Silicon Mac. Open the image and drag BankingCraft to Applications. |
| `BankingCraft-VERSION-source.tar.gz` | Matching committed source, locked Rust dependency sources in `vendor/`, build/package scripts and source/toolchain identifiers. |
| `SHA256SUMS.txt` | SHA-256 checksums for all five assets. |

The macOS deployment target is at least 11.0 (the bundle records the highest minimum required
by its native libraries). Starting with **0.1.0**, the macOS apps and DMGs are
**Developer ID signed and Apple notarized**, with stapled tickets for offline verification.
The signer is **Sven Carstensen**, team `Y322FFQ9N6`, using the authorized personal Apple account.
AppCreation GmbH remains the publisher. See [Apple signing](apple-signing.md) for maintenance.
Intel Mac users can still download the signed
[0.1.0 package](https://github.com/SvenCarstensen/BankingCraft/releases/tag/v0.1.0).
The older `0.0.10` DMGs remain unsigned and their apps are only ad-hoc signed.
Windows packages are **not Authenticode signed**, so Windows trust warnings may still appear.
This pipeline does not claim interactive compatibility with every supported OS or reader.

For Linux, a working X11 or Wayland desktop and system graphics drivers are required.
If FUSE is unavailable, run `./BankingCraft-VERSION-linux-x86_64.AppImage --appimage-extract-and-run`.
Smart-card access additionally needs the system PC/SC service and a compatible reader driver;
the AppImage does not install or start system services. PIN/TAN does not require a reader.
On Windows, the installer and portable ZIP include the Visual C++ runtime from the build runner.
The application uses OpenGL and needs a compatible graphics driver on Windows and Linux.
Uninstalling the application does not delete banking vaults or user configuration.

The existing [alpha limitations](../README.md#development-status-and-known-limitations) apply,
including limited live bank/payment validation. Public builds use BankingCraft's own
registered FinTS identity; activation may still vary by bank. Machine-local test overrides
and banking data are excluded from release packages. Packaged startup tests do not contact a bank.

### Upgrading to 0.2.5

This version adds calendar-month and custom date filters, opens the transaction
view with All selected, and exports the filtered selection as PDF. PDF, CSV and
camt.052 exports let you choose a filename and folder. The last selected export
folder is shared across formats and remembered after restarting the app. If that
folder is unavailable, the dialog starts in Downloads or the home folder.
Unsupported characters no longer abort PDF export. The report uses fallback fonts
and bitmap emoji support, or shows an explicit Unicode code with an explanatory note.
Existing encrypted vaults require no migration. Export-folder preferences are
stored separately from the vault; existing banking data is unchanged.

### Payment status metadata introduced in 0.2.1

Synchronize the bank connection to refresh the selected account's payment capabilities.
Instant transfers require both payment and status-query support; scheduled transfers
require the bank's dated-transfer operation. A disabled choice never falls back to a
standard transfer. The demo remains available without a bank connection.

Unresolved instant payments retain their bank reference in the encrypted vault. Use
**Status prüfen / Check status** in Payment orders to query that existing payment,
including after restarting the app. A missing reference requires checking the bank's
records. Do not submit a second payment to resolve an uncertain outcome.
Saving with an older app can discard the new status metadata; retain a vault backup
and use 0.2.1 or newer for further edits. See [payment behavior and offline validation](instant-payments.md).

### Verify the download

Download `SHA256SUMS.txt` from the same release. Compare the package's SHA-256 digest
using `shasum -a 256 <downloaded-file>` on macOS, `sha256sum <downloaded-file>` on Linux,
or `Get-FileHash <downloaded-file> -Algorithm SHA256` in Windows PowerShell.

After dragging the macOS app to Applications, the following commands verify its signature,
notarization ticket and Gatekeeper assessment:

```sh
codesign --verify --deep --strict /Applications/BankingCraft.app
codesign --display --verbose=4 /Applications/BankingCraft.app
xcrun stapler validate /Applications/BankingCraft.app
spctl --assess --type execute --verbose=2 /Applications/BankingCraft.app
```

The displayed authority must be `Developer ID Application: Sven Carstensen (Y322FFQ9N6)`
and the team must be `Y322FFQ9N6`. Gatekeeper should report `accepted` and
`source=Notarized Developer ID`. This optional command-line check uses Apple's developer
tools; ordinary installation does not require them.

## Creating the next version

1. Update the workspace version in `Cargo.toml`, the five workspace package entries in
   `Cargo.lock`, and both `CFBundleShortVersionString` and `CFBundleVersion` in `macos/Info.plist`.
2. Refresh and review the license bundle using `scripts/update-licenses.py`, and update
   `docs/release-notes.md`. Run `python3 scripts/release-version.py` to check version consistency.
3. Commit and push the changes. Run **Release packages → Run workflow** on the branch with
   `publish=false` and `sign_macos=true` to validate signed packages without creating a release.
   An explicit `sign_macos=false` allows ad-hoc macOS test artifacts without Apple credentials.
4. After a successful run, create and push an annotated tag matching the version, for example
   `git tag -a v0.2.6 -m 'BankingCraft 0.2.6'` and `git push origin v0.2.6`.

Alternatively, run the workflow on `master` with **publish** checked. This builds and tests the
current version, then creates its tag and publishes the release only after every check passes.
Publication always requires signed and notarized macOS packages, regardless of `sign_macos`.
This avoids a second build of the same commit. Manual publication is restricted to `master`;
an existing tag pointing to a different commit is rejected.

A version tag starts all three builds and the source archive job. After all jobs succeed,
the workflow validates the complete asset set, computes checksums, uploads the files to a
draft and publishes it as a **regular GitHub release marked Latest**, with the prerelease
flag disabled. These settings are applied at the final publication step, including when
an existing draft is resumed. The application's early-alpha limitations remain documented
in the README and release notes.
Releases starting with 0.1.1 contain five assets plus `SHA256SUMS.txt`: the Linux AppImage,
two Windows packages, the ARM64 macOS DMG and the matching source archive.
By default, manual workflow runs on a branch produce Actions artifacts only; manual runs on a version
tag follow the same publication rules as a tag push. Artifacts are retained for seven days;
published release assets remain attached to the release.

Published releases are never overwritten. If an upload fails, rerun failed jobs to finish the
draft. For changes to released application code, use a new version and tag.

Local development and replacement of an installed development app use ordinary Debug builds
without Developer ID signing, notarization or Apple uploads. Only required local ad-hoc
Mach-O signatures are applied. The signed distribution workflow above is reserved for an
explicitly requested public release; it does not replace the developer's installed Debug app.

## Packaging and source

`scripts/package-appimage.sh` uses versioned linuxdeploy/appimagetool/runtime downloads with
SHA-256 verification. It collects shared-library copyright notices alongside the reviewed
Rust notices and editable bank directory. The Linux package needs the host's graphics driver
and PC/SC service. Packaging-tool pins must be updated deliberately.

`scripts/package-release.py` packages already compiled binaries on Windows and macOS.
The Windows installer definition is `packaging/windows/BankingCraft.iss`.
The signed DMG path verifies its filesystem, bundle metadata, signatures on all embedded
Mach-O code, configured holder and team identity, hardened runtime, notarization tickets and Gatekeeper
acceptance. Native libraries and plugins are signed with the same identity. The main executable's
dynamic-library links must be system-only. Startup checks run the packaged executables for twelve seconds;
Windows also verifies silent installation and uninstallation.
The Windows startup test uses a checksum-verified Mesa llvmpipe driver because hosted VMs
do not guarantee a usable OpenGL context. It does not classify failures from application logs:
production diagnostics intentionally omit error payloads. Any startup failure still fails the test.
That driver is used only in the temporary test installation
and is not included in the installer or portable ZIP.

Extract the matching source archive and follow the platform prerequisites in the README.
Its `.cargo/config.toml` points to the bundled Rust sources, so `cargo build --release --locked
--offline -p bankingcraft` does not need to download crates. Rust 1.99.1 and the platform SDK/system
development libraries must still be installed. Source and binary archives identify the same commit.
