#[test]
fn digest_known_sha1_vectors() {
    let vectors = [
        ("", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
        ("abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
        (
            "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq",
            "84983e441c3bd26ebaae4aa1f95129e5e54670f1",
        ),
        ("The quick brown fox jumps over the lazy dog", "2fd4e1c67a2d28fced849ee1bb76e7391b93eb12"),
        ("Animemchik", "58b912e76cd99192512a9c820e211f9655b61626")
    ];

    for (message, expected) in vectors {
        let actual = mysha1::Sha1::new().digest_hex(message.as_bytes());
        assert_eq!(actual, expected);
    }
}

#[test]
fn default_starts_with_sha1_initial_state() {
    let mut sha1 = mysha1::Sha1::default();
    assert_eq!(
        sha1.digest_hex(b"abc"),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
}
