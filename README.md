# byte-freq

Byte frequency table and Shannon entropy for any file. Reads raw bytes, prints total size, entropy in bits per byte, and the most common byte values. Handy for spotting padding, line endings, or repeated markers in nginx access logs.

```sh
cargo run --release -- access.log --top 8
```

Sample output:

```text
file: access.log
bytes: 1048576
entropy: 4.3120 bits/byte
top 8:
  0x20 ' '     182344 17.39%
  0x2d '-'      90411  8.62%
```
