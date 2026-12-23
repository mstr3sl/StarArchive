# STAR binary archive format, version 1

This specification describes the 0.1.0 writer and reader. All integers outside JSON are unsigned little-endian. Byte offsets are zero based and ranges are half open. Concatenate numbered volumes before interpreting offsets.

## Container

| Offset | Length | Value |
|---:|---:|---|
|0|8|53 54 41 52 0D 0A 1A A7 (hex)|
|8|1|Version 1|
|9|1|Cipher 0 plain, 1 XChaCha20-Poly1305, 2 AES-256-GCM|
|10|1|Bit 0 private index, bit 1 keyfile required. Remaining bits zero|
|11|1|Reserved zero|
|12|4|Argon2 memory in MiB|
|16|4|Argon2 passes|
|20|16|Salt|
|36|16|Nonce prefix|
|52|48|Wrapped archive key and tag|
|100|variable|Concatenated protected block payloads, no inline headers|
|L − 8 − N|N|Protected UTF-8 JSON index|
|L − 8|8|N, including index authentication bytes|

L is logical archive length. Reject unsupported versions, ciphers, reserved values, and out-of-range lengths before allocation. Plain archives have bytes 10 through 99 zero. Keep v1 semantics for reading v1. Extensions that change mandatory behavior require a new version. Readers may ignore additional JSON object properties. No earlier public STAR revision exists.

## Key schedule and authentication

Generate independent salt, prefix and 32-byte content key from the OS cryptographic RNG per encrypted archive. Never append, patch, or reuse keys or prefixes on rewrite. Use password UTF-8 bytes without normalization, terminator or trimming. With bit 1 set append exactly the 32 raw bytes of unkeyed BLAKE3 over the entire keyfile, which must be 1 through 67,108,864 bytes. An empty password is allowed only with a keyfile. Use Argon2id v19, memory field times 1024 KiB, passes as stored, one lane, 32-byte output, salt from header, empty secret and associated data. Reject memory outside 64–512 MiB or passes outside 3–8 before running Argon2. Standard, High and Extreme use (64,3), (256,4), (512,6).

For an operation numbered i, build a 24-byte nonce by concatenating the prefix and LE64(i). XChaCha uses all 24 bytes. AES-GCM uses only the last 12 bytes. Both use 256-bit keys and append a 16-byte tag. AEAD parameters below are (key, number, associated data, plaintext).

* Wrap the content key with (Argon2 output, 0, header[0..52], content key). Store ciphertext followed by tag at offset 52.
* Protect each compressed block with (content key, block number starting at 1, full 100-byte header H, codec output).
* Index number I is 18446744073709551615. With private names, use (content key, I, H, index JSON bytes J). Otherwise store J followed by the tag from (content key, I, H concatenated with J, empty plaintext). N is determined by that protected frame and must consume exactly the remaining bytes before its own length field.
* For cipher 0 store payload P followed by BLAKE3(H || LE64(i) || P), 32 raw bytes. P is codec output or J. These checksums detect corruption. Anyone may recompute them.

Check the key wrap, then index authentication, then structural invariants before extraction. Authenticate each needed block before decompression. A full test must cover every block. Selective extraction verifies only the index and touched blocks. A complete replacement by an independently valid archive cannot be detected without a separate trusted identity.

## Index and file layout

Example unprotected index for one empty file and no data blocks

    {"entries":[{"path":"notes.txt","dir":false,"size":0,"mtime":1700000000,"mode":420,"packed":0}],"blocks":[]}

Entries are ordered. Each path is relative UTF-8 with slash separators and no trailing slash. Keep the supplied Unicode spelling. Directories and empty files consume zero bytes. Each size is an unsigned 64-bit integer. Modification time is signed integral Unix seconds (zero means unspecified), mode is low nine Unix permission bits as an integer (zero means default). Windows maps read-only files to 0444, writable files to 0644 and directories to 0755 in octal. The optional packed field is a derived display hint, written as zero and ignored. Object field order and whitespace are immaterial to JSON parsing. Verify integrity against the exact stored bytes before parsing. Reject duplicate required properties.

Each block descriptor is [codec, rawLength, protectedLength]. The concatenation of decoded blocks equals the concatenation of all file bodies in entry order, without alignment. A file may span many blocks. Solid blocks can span multiple files. Sum prior raw lengths and file sizes to intersect file ranges with block ranges. Physical block offsets are 100 plus the sum of preceding protected lengths. For a slice [a,b) of a block of raw length r and protected length p, attribute floor(bp/r) minus floor(ap/r) packed bytes to that slice.

| Codec | Payload before protection |
|---:|---|
|0|Stored raw bytes|
|1|One Zstandard frame without external dictionary|
|2|Raw LZMA2 stream, 1,048,576 byte dictionary, no preset dictionary, end marker|
|3|Raw LZ4 block without a size prefix|
|4|Raw RFC 1951 DEFLATE stream|

Raw length is 1 through 1,048,576. Codec output must be nonempty and at most raw length. The writer stores incompressible blocks. Require exact decoded length. The protected length adds 16 or 32 bytes. Enforce both length sums, including the exact end of the payload area. Use checked arithmetic. Limit protected index to 201,326,592 bytes, entries and blocks each to 1,500,000. Reject traversal, Windows device names, control characters, absolute paths, alternate streams, duplicate names ignoring lowercase differences and unsafe destination links. This implementation limits depth to 128, path to 4096 UTF-8 bytes and each segment to 255. Extraction has independent policy limits.

## Volumes and recovery

Split a completed byte stream at fixed byte intervals of at least 65,536 bytes. Append .001, .002 and so on with minimum three decimal digits, maximum 100000 volumes. The last may be shorter. Only the first starts with the header. No extra per-volume bytes. A missing interior part or truncation must fail integrity checks. A .star.recovery file is an optional full, unsplit, byte-identical replica. Repair validates this replica in full and writes a new .repaired.star file. No parity correction or password bypass is defined.

