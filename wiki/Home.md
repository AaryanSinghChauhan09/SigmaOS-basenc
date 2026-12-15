# SigmaOS-basenc

`SigmaOS-basenc` is a byte-faithful Rust port of the `basenc(1)`
command from GNU coreutils 9.4: it encodes and decodes binary data in
eight alphabet/encoding schemes — `--base64`, `--base64url`,
`--base32`, `--base32hex`, `--base16`, `--base2msbf`, `--base2lsbf`,
and `--z85`.

## What it does

`basenc [OPTION]... [FILE]` — encode or decode FILE (or standard
input) to standard output.

Supported surface:

- **All eight encodings** — RFC 4648 base64/base32 families,
  base16, MSB/LSB-first base2, and the ZeroMQ Z85 alphabet.
- **Stateful decode contexts** — gnulib `base64_decode_ctx` /
  `base32_decode_ctx` ports: 4/8-char group buffers spanning input
  block boundaries, newline skipping, and partial final groups that
  emit floor bits before reporting `invalid input`.
- **Alphabet quirks** — base32hex translates hex→norm before decode
  so `W`..`Z` pass through as norm values; base64url translates
  `-`/`_` and rejects any `+`/`/` in the block ("reject base64
  input"); z85 keeps NUL bytes under `-i` because gnulib
  `strchr(set, '\0')` matches the terminator.
- **Per-codec block sizes** — unified `DEC_BLOCKSIZE` 4200 for
  `basenc`; the standalone `base64`/`base32` siblings use 3072/5120.
- **`-i`/`--ignore-garbage`** — filters non-alphabet bytes per
  block using each codec's `isbase` predicate.
- **`-w`/`--wrap`** — output column wrapping (default 76, `0`
  disables) via `xstrtoimax` diagnostics: `invalid wrap size: ‘x’`.
- **CLI** — getopt_long(`"diw:"`) emulation with permutation,
  encoding-selector long options with unique-prefix/ambiguity
  handling, `missing encoding type` / `extra operand` usage errors,
  and GNU 9.4 `--help`/`--version` text.

## Verification

Differential-tested byte-identical (modulo argv[0] identity) vs GNU
basenc 9.4 across ~11,000 cases: all eight codecs × encode/decode ×
`-i`/`-w` matrix, block-boundary sizes (30 719/30 720/30 721,
4 199/4 200/4 201, 65 536, 100 000), RFC 4648 vectors, and
randomized mutation fuzzing of encoded streams.

Notable bugs caught by fuzzing and fixed: `usize` underflow in the
base32/base64 slow-path encoders, wrap column emitting NUL padding,
dropped partial decode groups, base32hex `W`–`Z` pass-through,
base64url `+`/`/` block rejection, the z85 NUL `strchr` quirk, and
the unified-vs-split `DEC_BLOCKSIZE` selection.

## Build

```sh
cargo build --release
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```
