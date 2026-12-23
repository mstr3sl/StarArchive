# 0.2.0 verification

The STAR reader now bounds array growth while decoding, rejects impossible footer lengths before Argon2 work and enables upstream Argon2 zeroization support. This does not guarantee complete memory erasure. Native extraction verifies selected data before starting output, then authenticates it again when writing. Filesystem races, errors during publication, cancellation and untrusted import resource usage remain release risks.

Windows release tests covered codec round trips, credentials, integrity, split recovery, cancellation, names, expansion limits, large-file handling and parser mutation. Python interoperability and foreign-format tests passed. No external release upload was performed.

A statically linked x86-64 Linux CLI was cross-built using cargo-zigbuild and Zig 0.14.1. It ran on a locally booted Alpine Linux 6.12.115 virtual kernel with QEMU. The Linux guest tested and extracted a Windows-created v1 guide, built a new solid archive, extracted it and compared FORMAT.md. That archive was returned over the emulated serial port and extracted by Windows. All three copies had SHA-256 77d7de7c294820fa2b54d010e2a8a4b9ab2fabf687ca956090263a77271ba57b. A second exchange used Windows XChaCha20-Poly1305 and Linux AES-256-GCM with a disposable test password. Both directions passed with the same file digest. Windows passed 13 Rust tests including a final-block corruption regression, an isolated NSIS lifecycle, and a packaged GUI quick-create checked by the CLI. Linux DEB packaging was checked by inspecting the archive only. Both macOS CLI targets linked via Zig with warnings about the missing Xcode SDK. Only Mach-O CPU, executable header, dependencies and entry command were inspected. No runtime, Developer ID or notarization verification was possible. No Linux desktop runtime or macOS runner was available for native GUI validation.

Build the Linux CLI with a Rust installation containing the x86_64-unknown-linux-musl target, Zig and cargo-zigbuild on PATH.

    cargo zigbuild --locked --release -p star-cli --target x86_64-unknown-linux-musl

For the previous baseline and outstanding checks see below.

# Verification record for 0.1.0

Windows x86-64, Rust 1.100.1 GNU, GCC 16.2, Node 24.18, NSIS 3.11. Local, unsigned evaluation packages.

* Ran release-mode Rust tests, including a 4 GiB + 12,345 byte zero-filled file plus additional members, Unicode paths, empty folders, split reassembly, selective reads, replica recovery, modified data and wrong-password rejection. The large case streams a full archive test. It does not materialize a second 4 GiB extracted copy.
* Created a real source tree archive, extracted it, and compared contents. Independently read plain and encrypted three-block store fixtures in Python with BLAKE3, Argon2, libsodium and AES-GCM. See tests/interop.py.
* Tested ZIP and TAR creation and extraction. Extracted a compressed RAR5 fixture from rar-reader's libarchive fixture set, 7za output, and Python-generated TAR.GZ, TAR.XZ, GZ, XZ, BZ2 and ZST. Ran rejection checks for traversal, absolute paths, device names, streams and TAR hard and symbolic links.
* Ran 10,000 deterministic parser mutations plus 1,000 file path mutations through the extraction harness. The LLVM libFuzzer Windows adapter did not compile under MinGW GCC. The same harness code ran with the deterministic driver. The coverage-guided job targets Linux CI and remains unverified.
* Built React with TypeScript checks and Vite. Opened the native Windows GUI, inspected the create dialog, made an archive and pressed Test. On the final portable package exercised quick creation and Extract Here and compared SHA-256 of the original and restored text file. A Windows manifest issue seen in an intermediate package was fixed using the MinGW link script. The test-only binary can still print the duplicate manifest warning with stock MinGW.
* Installed, reinstalled and removed the final NSIS payload in a separate temporary directory using /TESTLOCAL and verified the installed CLI version. This bypasses registry and shortcut changes. Interactive setup, actual Explorer menu registration, file defaults, OS upgrade behavior and removal of live registry keys have not been validated.
* The GitHub Actions workflow was authored and YAML parsed locally. No repository push, hosted run, cross-OS interchange, signing, notarization, ARM64 execution or Linux/macOS artifact build was performed. No test with a 100 GB corpus or millions of real files was run. No guarantee is made about performance at those sizes.

## Recheck on a release candidate

1. On a disposable Windows user profile, install with all options. Review the prompts, use each shell verb, inspect file defaults, change component choices on upgrade and uninstall. Check that unrelated associations survive.
2. On macOS and Linux, test the packaged file association, menus, notifications and non-English names. Verify checksums on extracted files from all three operating systems.
3. Test the encrypted creation and unlock dialogs with disposable credentials, cancellation, disk exhaustion, long paths, mixed permissions, large indexes, high DPI, screen readers and interrupted multi-volume publication.
4. Review dependency advisories, native code and license obligations on each target, audit the format and threat model independently, then sign and retest final artifacts.


