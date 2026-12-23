# Local Windows x64 measurements

One 64 MiB synthetic file with 8,192 chunks, each containing 2,048 seeded pseudorandom bytes and 6,144 repeated text bytes. Each tool ran as a subprocess on the same machine. The harness verified SHA-256 equality after extraction. Times include process startup and I/O. Working set is the highest observed process peak working set in MiB. Samples are polled and can miss short peaks.

| Tool | Create s | Extract s | Create MiB/s | Extract MiB/s | Peak MiB create / extract | Packed bytes | Packed / original |
|---|---:|---:|---:|---:|---:|---:|---:|
| StarArchive 0.1.0 auto, normal |0.100|0.071|640|901|20.4 / 8.7|16,871,177|25.14%|
| 7za 21.07 defaults |0.793|0.381|81|168|199.6 / 88.3|17,048,278|25.40%|
| Python zstandard 0.26.0 level 4 |0.217|0.133|295|481|25.8 / 24.1|16,864,768|25.13%|

These are the last local run's values. An earlier development run took 0.133 / 0.081 s for STAR, 1.159 / 0.399 s for 7za and 0.277 / 0.160 s for Python zstandard. Python interpreter startup, differing thread counts and codec settings, filesystem caching and a single highly repetitive corpus make the numbers unsuitable for general performance claims. The Python row measures a single Zstandard stream through Python bindings. It does not measure the native zstd CLI.

## Password profiles

Each row created a tiny encrypted file with a fresh random password over stdin, including CLI launch, key derivation, compression, encryption and filesystem sync.

| Argon2id | Memory | Passes | Wall seconds | Process peak MiB |
|---|---:|---:|---:|---:|
|Standard|64 MiB|3|0.114|70.3|
|High|256 MiB|4|0.488|262.3|
|Extreme|512 MiB|6|1.479|518.3|

The earlier run took 0.164, 0.584 and 1.843 seconds respectively. Standard remains the default to allow operation on memory-constrained systems. This measurement does not assess password strength or attack cost.

## Repeat

Install Python 3.11, 7za and the two Python packages, then run from the repository root.

    python -m pip install psutil zstandard
    python benchmarks/run.py target/release/star.exe C:/tools/7za.exe

Use the actual path to each executable. The harness generates temporary data locally.

