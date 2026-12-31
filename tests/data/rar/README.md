Test archives from [rarchive](https://crates.io/crates/rarchive) (MIT), the RAR reader Lince Explorer uses.

- `enc-files.rar`: RAR 5, per-file encryption, names visible. Password `şifre 123`.
- `enc-solid-headers.rar`: RAR 5, solid, names encrypted too. Same password.
  Both hold `a.txt` (15,600 bytes), `klasör/b.bin` (120,000 bytes) and the empty `klasör/boş.txt`.
- `many-blocks.rar`: WinRAR 7.12, solid: a short text and a 4,000,000-byte file in 245 blocks.
