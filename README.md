<p align="center">
  <img src="assets/star.svg" width="88" alt="">
</p>

<h1 align="center">StarArchive</h1>

<p align="center"><strong>Compress. Encrypt. Protect.</strong><br>
Create and explore archives offline from your desktop or terminal.</p>

<p align="center">
  <a href="https://github.com/mstr3sl/StarArchive/releases/tag/v0.2.0"><b>Release notes</b></a> &nbsp; · &nbsp;
  <a href="docs/CLI.md">CLI commands</a> &nbsp; · &nbsp;
  <a href="FORMAT.md">STAR format</a> &nbsp; · &nbsp;
  <a href="SECURITY.md">Security</a> &nbsp; · &nbsp;
  <a href="docs/BUILD.md">Build from source</a>
</p>

## Download v0.2.0

> [!IMPORTANT]
> **Prerelease for evaluation.** Keep your originals. The Windows builds are self-signed, so Windows may show an unknown publisher warning. The macOS builds have not been run on a Mac.

| Platform | Download | Included |
| :--- | :--- | :--- |
| **Windows 10/11** · x64 | [**Installer**](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-Setup-x64.exe) · [Portable ZIP](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-Portable-x64.zip) | Desktop app and CLI |
| **Linux** · x64 | [Tarball](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-CLI-Linux-x64.tar.gz) · [Debian package](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-CLI-Linux-x64.deb) | CLI only |
| **macOS** · Apple Silicon | [ARM64 tarball](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-CLI-macOS-arm64.tar.gz) | Experimental CLI |
| **macOS** · Intel | [x64 tarball](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-CLI-macOS-x64.tar.gz) | Experimental CLI |

[SHA-256 checksums](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/SHA256SUMS.txt) &nbsp; · &nbsp; [Sample archive](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-Guide.star) &nbsp; · &nbsp; [Test results and limitations](docs/VALIDATION.md)

## Try it on Windows

1. **Install or unpack.** Run the installer, or extract the entire portable ZIP and open `stararchive.exe`. Keep `WebView2Loader.dll` beside it. Both versions require Microsoft Edge WebView2 Runtime.
2. **Explore a sample.** Open [StarArchive-Guide.star](https://github.com/mstr3sl/StarArchive/releases/download/v0.2.0/StarArchive-Guide.star), select **Test**, then extract the guide into an empty folder.
3. **Create your own.** Drop files or folders into the workspace, choose **Create archive**, and save as `.star`. Enable encryption to protect the contents and filenames.

> [!WARNING]
> Save your password and any required keyfile separately. Losing either can permanently lock you out. A recovery copy needs the same credentials.

## Work from the terminal

Run `star` from your PATH, or use `.\star.exe` in PowerShell from the portable folder. The encrypted example prompts for a password.

```sh
star create backup.star ./documents --encrypt
star list backup.star
star test backup.star
star extract backup.star --output ./restored
```

[More CLI examples](docs/CLI.md) cover selective extraction, keyfiles, split archives, compression presets and recovery.

## Choose a format

| Format | Create | Browse and extract | Best use |
| :--- | :---: | :---: | :--- |
| **STAR** | Yes | Yes | Authenticated encryption, private filenames, split volumes and recovery copies |
| **ZIP · TAR** | Yes | Yes | Unencrypted exchange with other tools |
| **7z · RAR · TAR.GZ · TAR.XZ** | — | Yes | Importing supported, unencrypted archives |
| **GZ · XZ · BZ2 · ZST** | — | Yes | Decompressing individual streams |

STAR supports Zstandard, LZMA2, LZ4, Deflate and uncompressed storage. Password protection uses Argon2id with XChaCha20-Poly1305 or AES-256-GCM. Processing stays on your device.

## Project documentation

- [Format specification](FORMAT.md) covers the header, index, blocks and encryption layout.
- [Security and trust boundaries](SECURITY.md) explains extraction safeguards and remaining risks.
- [Build and packaging](docs/BUILD.md) includes the Rust workspace, Tauri setup, CI and signing steps.
- [Benchmarks](benchmarks/RESULTS.md) documents the workload and measurements for the earlier 0.1.0 build.

Distributed under the [evaluation license](LICENSE). See [third-party notices](NOTICES.txt).
