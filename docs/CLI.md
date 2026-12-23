# Command-line reference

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

