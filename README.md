# StarArchive 0.2.0

**Compress. Encrypt. Protect.**

Offline desktop archiver with a Rust engine, standalone **star** CLI, Tauri 2 shell, and React/TypeScript interface. This is an unsigned evaluation build. Windows x64 has desktop and CLI packages. Linux and macOS artifacts contain the standalone CLI only. The macOS cross-builds are experimental and have not been run. Keep your originals. Read [security notes](SECURITY.md) and [validation results](docs/VALIDATION.md) before entrusting important files to it.

## Start on Windows

Use Windows 10/11 x64 with an installed Microsoft Edge WebView2 Runtime. Either run StarArchive-Setup-x64.exe for the current user or unzip the entire portable package into a writable folder and launch stararchive.exe. Keep WebView2Loader.dll alongside the executable on the GNU build. No account or network service is required to work with archives.

The installer offers the CLI, .star association, Explorer actions and shortcuts. Classic verbs may appear under **Show more options** in Windows 11. Windows may retain a previous default app. Close StarArchive before reinstalling. Use Windows Installed apps to uninstall. Changes to selected components on an in-place update may require uninstalling the previous version first. The CLI is installed beside the desktop executable. It is not added to PATH.

1. Choose **Add files** or **Add folder**, or drop sources onto the workspace. Dropping one recognized archive opens it. Use Add files to include an archive as data.
2. Choose a level and click **Create archive**. Select the destination and extension. Native STAR offers block compression, splitting, a full recovery replica and encryption. ZIP and TAR export are unencrypted.
3. With encryption enabled, save the generated or chosen password somewhere safe. An optional keyfile can be the sole credential or a second required input. **Lost credentials can make all copies permanently inaccessible.**
4. Open an archive to browse, filter or sort. Click a directory name to enter it or use the breadcrumb to go back. Check entries for selective extraction. Extract Here targets the containing directory. Existing files are never intentionally replaced.
5. Choose **Test** to read and check all members. Re-enter credentials for protected operations. Settings controls expansion limits. Use Ctrl+N for a new workspace, Ctrl+O to open and Ctrl+F to search an open archive.

## CLI examples

Use the full executable path or prefix star with .\ in PowerShell when it is in the current folder. The following are separate examples. Output files must not already exist.

    star --version
    star --help
    star create backup.star ./documents
    star create project.star ./project --level ultra --solid
    star create private.star ./documents --encrypt --profile high
    star create media.star ./media --algorithm zstd --threads 4 --memory 256
    star create vault.star ./documents --encrypt --keyfile ./vault.key --aes
    star create split.star ./documents --split 104857600 --recovery
    star list split.star.001
    star info backup.star
    star test backup.star
    star extract backup.star
    star extract backup.star documents/report.txt --output ./restored
    star extract vault.star --keyfile ./vault.key --encrypt --output ./decrypted
    star repair split.star.001 --output ./repaired.star
    star create export.zip ./documents
    star create export.tar ./documents

An encrypted archive without a keyfile prompts automatically. With --keyfile, also pass --encrypt to prompt for a combined password. Use --password-stdin only with a secure pipe. Without --output, extraction creates a directory named after the archive stem. If a regular file already has that name, pick a different output directory. Use forward slashes in member names. --split is in bytes, the GUI uses MiB. Repair needs the adjacent .star.recovery file and produces a fresh unsplit archive. The CLI can repair when the original cannot be opened.

Choose --algorithm auto, store, zstd, lzma2, lz4 or deflate. The levels store, fastest, fast, normal, maximum and ultra choose codec-specific settings. Auto selects LZ4 for fastest, raw LZMA2 for ultra, Zstandard otherwise, and avoids recompressing common media extensions. Store skips compression. LZ4 has a fixed mode. A block that does not shrink is stored. Solid mode groups neighboring data with the same codec into blocks up to 1 MiB. Workers are limited to one per 64 MiB of configured budget. --threads 0 uses available concurrency within that budget.

## Architecture

| Directory | Responsibility |
|---|---|
| crates/star-format | v1 index and structural checks |
| crates/star-crypto | credential handling, key wrapping, AEAD and checksums |
| crates/star-compression | bounded codec adapters |
| crates/star-core | inputs, block scheduling, volumes, extraction and foreign formats |
| crates/star-cli | prompt and CLI entry point |
| desktop | React UI and Rust/Tauri bridge |
| installers | Windows NSIS, Linux integration and macOS notes |
| tests, fuzz, benchmarks | interoperability, package tests, mutation harnesses and measurements |

[Binary format](FORMAT.md) · [Security](SECURITY.md) · [Measurements](benchmarks/RESULTS.md) · [Release checks](docs/VALIDATION.md)

## Build from source

Install Git, Rust stable with Cargo and rustfmt, a native C/C++ build toolchain and Node 24 with npm. The tested toolchain was Rust 1.100.1, Node 24.18, MinGW-w64 GCC 16.2 and NSIS 3.11. For MSVC install the Visual Studio C++ workload and Windows SDK. Use WebView2 on Windows and Xcode command line tools on macOS. Dependency fetching requires network access on the first build. Commands below start at the repository root, using Cargo's default target directory.

    npm --prefix desktop ci
    npm --prefix desktop run build
    cargo build --locked --release -p star-cli
    cargo build --locked --release -p stararchive
    cargo test --locked --release --workspace -- --include-ignored
    cargo test --manifest-path fuzz/Cargo.toml --release --no-default-features --lib

The large-file test needs at least 5 GiB of temporary disk space. For live development run the following in two terminals from the root.

    npm --prefix desktop run dev
    cargo run --no-default-features -p stararchive

On Windows with MinGW use the link script below for the final GUI binary. It avoids duplicate manifests on newer GCC. Skip the first line on MSVC. Set the NSIS path as appropriate. The PowerShell packaging script uses the release folder by default and also accepts -Bin and -Out.

    .\installers\windows\mingw.ps1
    .\installers\windows\package.ps1 -NSIS "C:\Program Files (x86)\NSIS\makensis.exe"
    .\tests\installer.ps1 -Setup .\release\StarArchive-Setup-x64.exe

For macOS on the native CPU or both architectures use the Tauri bundler. See [macOS checklist](installers/macos/README.md).

    cd desktop
    npm run tauri build -- --bundles app,dmg
    rustup target add aarch64-apple-darwin x86_64-apple-darwin
    npm run tauri build -- --target universal-apple-darwin --bundles app,dmg

For Ubuntu 22.04 install native packages, then build from the root. Other distributions need equivalent GTK 3, WebKitGTK 4.1, AppIndicator, librsvg and development packages. The separately built CLI does not depend on the GUI.

    sudo apt-get update
    sudo apt-get install -y build-essential pkg-config libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev libssl-dev patchelf libfuse2 rpm
    cd desktop
    npm ci
    npm run tauri build -- --bundles deb,rpm,appimage

For other Linux distributions, mark the AppImage executable and run it, or install the locally built binaries in a user PATH directory. From the repository root, after building, optional integration for GNOME and KDE can be installed as follows. The helper needs desktop-file-utils and shared-mime-info. Install libnotify tools for completion notifications.

    install -Dm755 target/release/stararchive "$HOME/.local/bin/stararchive"
    install -Dm755 target/release/star "$HOME/.local/bin/star"
    sh installers/linux/integrate.sh

## Extra tests

    python -m pip install psutil zstandard argon2-cffi pynacl cryptography blake3
    python tests/interop.py target/release/star.exe
    python tests/imports.py target/release/star.exe C:/tools/7za.exe
    python benchmarks/run.py target/release/star.exe C:/tools/7za.exe

Coverage-guided fuzzing is configured for Linux with nightly Rust and cargo-fuzz. Use an isolated temporary test environment.

    rustup toolchain install nightly
    cargo install cargo-fuzz --locked
    cargo +nightly fuzz run index -- -max_total_time=60 -max_len=65536
    cargo +nightly fuzz run extract -- -max_total_time=60 -max_len=4096

## Known limits and release status

* Windows x64 and an emulated Linux x64 CLI have been exercised locally. CI is prepared for Windows, macOS Intel and Apple Silicon, and Linux x64 and ARM64. Windows ARM64 is untested. Linux and macOS desktop packaging remains pending. macOS uses default native menus and a Finder open handler. No Finder extension, native Windows 11 compact-menu extension or GNOME shell extension ships here.
* New archives are created from a staged list. Appending to or editing an existing archive in place is unsupported. Recovery is a complete replica, not parity. Creating splits or recovery needs temporary disk space for an additional full archive. Split publication and extraction are not transactional across files.
* Metadata covers modification time to seconds and basic permissions. Zero uses defaults. ACLs, ownership, xattrs, symlinks and hard link identity are not preserved. Many imported formats lack per-entry packed sizes or dates. Compressed TAR and single-stream imports may require a full decode just to list. RAR uses a single-volume reader. Encrypted imports, all codec variants, and self-extracting files are outside tested scope.
* Pause and cancel operate at cooperative checkpoints. Derivation, some directory reads, large library calls and final publication may delay them. Progress and time estimates are approximate. Some imports have unknown totals. The UI pages rows but still holds the entire directory index. Memory and scale limits are covered in SECURITY.md.
* Signing, notarization, production license selection, complete third-party review, independent security assessment, and a full multi-platform test pass remain outstanding. The included LICENSE is provisional for evaluation, with rights retained by the owner. NOTICES.txt captures the Windows dependency inventory and available notices.



## Windows signing

The standard build is unsigned. For local test packages, supply a code-signing certificate thumbprint from the current user's Personal certificate store. Use a separate output directory. The private key stays in the signing provider. The script signs staged copies of the two application executables, the NSIS uninstaller and the completed installer. The portable package contains the signed executables.

    .\installers\windows\package.ps1 -NSIS "C:\Program Files (x86)\NSIS\makensis.exe" -Out .\release-test -SignThumbprint $thumbprint -TestOnly

TestOnly permits a self-signed certificate with an untrusted root on English Windows. Verify the output independently. A test signature does not establish public trust. Do not install the certificate as a trusted root. For a verified publisher, use the appropriate trusted provider, omit TestOnly and configure a trusted timestamping service before distribution. This script does not timestamp signatures. Never commit signing keys, credentials or certificates.
