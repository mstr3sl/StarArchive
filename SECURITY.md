# Security and trust boundaries

This pre-release build has had local functional testing. It has not undergone independent cryptographic review, application penetration testing, or a complete third-party dependency and license audit. Do not use a single archive as the only copy of irreplaceable data.

## Credentials

Password protection is opt-in. Encrypted STAR archives use a random content key. RustCrypto implements XChaCha20-Poly1305, AES-256-GCM and Argon2id. See [FORMAT.md](FORMAT.md) for exact domains, algorithms, associated data and bounds. Design references include [RFC 9106](https://www.rfc-editor.org/rfc/rfc9106), [RustCrypto XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/0.10.1/chacha20poly1305/) and [RustCrypto AES-GCM](https://docs.rs/aes-gcm/0.10.3/aes_gcm/). Profiles are application settings, not a certification or a claim to implement an RFC profile verbatim. Use hardware suitable for the selected library, particularly when choosing AES.

* Protect filenames unless public directory information is intentional. In this version a public index is visible on disk, but StarArchive still requires credentials to authenticate it before displaying the entries. Encrypted archives expose physical size, protection settings and index length.
* Store the password and keyfile separately from the archive. A changed keyfile is a different keyfile. Credentials cannot be reset. A recovery copy uses exactly the same credentials.
* The command line has no password-value option. Prefer the interactive prompt. Only feed --password-stdin from a trusted pipe, never type a password into shell history. The GUI password meter is a length and character heuristic. Generated passwords use the system webview's cryptographic random source. Save a generated password before starting.
* Rust uses zeroizing buffers for passwords, keyfile bytes, derived keys and content keys where possible. JavaScript strings, IPC, codec buffers, transient copies, operating system swap, third-party internals and crash dumps do not have guaranteed erasure. No password database, telemetry, upload service, master password or hidden recovery key is implemented. Recent archive paths live in the current UI session. The OS and webview can maintain their own caches and usage records.
* The app supplies integrity checking, not publisher identity. An attacker can replace a whole archive. An unencrypted checksum cannot prove origin. Authenticate distribution separately. Recheck paths and resist unexpected requests for credentials.

## Extraction

STAR v1 verifies the header and index before decoding. Each required data block is verified before decompression. STAR extraction runs a full preflight decode of selected members and checks existing member paths before writing, then verifies blocks again during the write pass. This doubles decoding work. Imported formats do not yet have this preflight. Listing checks the index. Test checks the full archive. Only a full test covers unselected content. Imported formats have their own checksum rules and incomplete integrity coverage. TAR headers alone do not authenticate file content.

Extraction accepts regular files and directories. It rejects traversal, disallowed names, symlinks and reparse points encountered on output paths. Imported links are rejected or flattened to ordinary file bytes by the format reader. No hard or symbolic link is created from an archive instruction. Files are staged locally and published with no-clobber persistence. Executable bits can be restored on Unix. Nothing extracted is launched. Do not extract untrusted archives into startup, system or application directories.

There is no whole-directory transaction. Completed members may remain if a later one fails or the operation is cancelled. Conflicting directories can be merged. Windows case folding, short aliases and Unicode normalization differ across filesystems. Use a new private directory. Do not allow concurrent writes or link swaps in source or output trees. Path checks and filesystem operations are separate and do not prevent an adversarial local race.

## Resource controls

The default expanded-size ceiling is 512 GiB, adjustable in Settings and with --max-bytes. The default file ceiling is 1,500,000. Lower both before opening unknown archives. The STAR index has a 192 MiB wire limit. The decoder checks the format count ceilings during array parsing. Smaller user limits are evaluated after parsing. The worker setting budgets compression concurrency, not total process resident memory. Metadata, JSON expansion, duplicate detection, Argon2, frontend state and third-party decoder workspaces are separate. Index parsing and imported central directories can consume memory before per-entry checks. Large numbers of entries can exhaust RAM. No disk quota, process sandbox, absolute CPU timeout, or guarantee against all decompression bombs is provided. Inspect unfamiliar inputs in an isolated environment.

First-party Rust engine crates and the desktop entry point forbid unsafe Rust source. Third-party codecs, platform bindings, Tauri, the WebView2 loader, native libraries and generated code have separate safety boundaries. This is not an audit of their internals. The Windows packages are unsigned. Verify checksums from a trusted copy before installing.

Report issues privately to the project owner with the platform, version, minimal synthetic reproducer and expected behavior. Never send private archives, passwords or keyfiles.

