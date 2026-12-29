# mysha1

An educational SHA-1 library written in Rust. It provides both a binary digest
and its hexadecimal representation. On x86_64, it automatically uses SHA-NI
when supported by the CPU; otherwise, it falls back to the portable
implementation.

> **Warning:** SHA-1 is cryptographically broken for applications that require
> collision resistance. Do not use it for new security-sensitive applications,
> signatures, password storage, or authentication. Use a modern algorithm such
> as SHA-256 or SHA-3 instead.

## Usage

Add the Git repository as a dependency:

```toml
[dependencies]
mysha1 = { git = "https://github.com/Animemchik/mysha1.git" }
```

```rust
use mysha1::Sha1;

fn main() {
    let mut sha1 = Sha1::new();

    let digest: [u8; 20] = sha1.digest(b"abc");
    let hex = sha1.digest_hex(b"abc");

    assert_eq!(
        hex,
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(digest.len(), 20);
}
```

`digest` returns 20 bytes. `digest_hex` returns 40 lowercase hexadecimal
characters. Both methods reset the internal state before hashing, so a `Sha1`
instance can be reused.

## Tests and benchmarks

```sh
cargo test --release
cargo bench --bench digest
```

The benchmark compares the binary and hexadecimal digests with the `sha1` crate
for several input sizes. Results vary depending on the CPU, target architecture,
and environment.

To inspect the generated assembly, enable the `inspect` feature:

```sh
cargo rustc --release --lib --features inspect -- --emit=asm
```

This disables the hardware backend and preserves separate round names for
inspection. This configuration is intended for learning, not for performance
measurements.

## License

This project is distributed under the MIT License. See [LICENSE](LICENSE).
