#!/usr/bin/env python3
# Copyright 2026 Open Rattle contributors
# SPDX-License-Identifier: Apache-2.0
"""Makes test cases for `aead::tests::cases_from_another_implementation`,
`x25519::tests::cases_from_another_implementation` and the ignored tests of
`p256::tests`.

    outside.py COUNT SEED > cases.txt          # ChaCha20-Poly1305
    outside.py x25519 COUNT SEED > x.txt       # X25519
    outside.py gcm COUNT SEED > g.txt          # AES-128-GCM and AES-256-GCM, made with `cryptography`
    outside.py x25519-wycheproof FILE > x.txt  # Wycheproof's x25519_test.json
    outside.py p256-random N SEED > e.txt      # N ECDSA P-256 cases made with `cryptography`
    outside.py p256-verify FILE                # checks our signatures with `cryptography`
    outside.py p256-wycheproof FILE der|p1363 > w.txt  # Wycheproof's ecdsa_secp256r1_sha256 files
    outside.py p256-nonces KEY DIGEST COUNT    # the first COUNT nonces of RFC 6979 3.2 (hex in), no packages

The cases are made by OpenSSL, not by this crate: ChaCha20 with `openssl enc
-chacha20` and Poly1305 with `openssl mac poly1305`, joined by the construction
of RFC 8439 section 2.8 written out below. It needs the `openssl` command line
(3.x) and nothing else: no Python package, no network. A line is
`key nonce aad message sealed valid|invalid` in hex, `-` for nothing. Then:

    RATTLE_CRYPTO_CASES=cases.txt asked aead::tests::cases_from_another    # README.md has this function

One line in four is followed by a copy with one flipped bit, which must be
refused. None of this is part of the normal test run.

The X25519 cases are made by OpenSSL too, with `openssl pkey` (the public key of
a secret) and `openssl pkeyutl -derive` (the shared secret), the keys written as
DER by hand. A line is `secret peer shared` in hex, where `shared` is `-` if
OpenSSL refuses because the result is all zeros (so does `shared_secret`):

    RATTLE_X25519_CASES=x.txt asked x25519::tests::cases_from_another

The AES-GCM cases need the Python package `cryptography` (its AESGCM, which is OpenSSL's). A line is
`key nonce aad message sealed valid|invalid` in hex, `-` for nothing, the key 16 or 32 bytes, messages
from 0 to 70,000 bytes. One line in four is followed by a copy with one flipped bit, which must be refused:

    RATTLE_GCM_CASES=g.txt asked gcm::tests::cases_from_another

The ECDSA P-256 cases need the Python package `cryptography` (OpenSSL 3.2 or later, for
its deterministic signing). A line of `p256-random` is `secret message public_key
deterministic_signature random_signature` in hex (`-` for an empty message): the public
key is the 65 bytes `04 x y`, the first signature is OpenSSL's ECDSA with the RFC 6979
nonce, the second one has a random nonce. Our signature has to equal the first, and
our verifier has to accept both. Then our signatures go back to OpenSSL:

    RATTLE_P256_CASES=e.txt RATTLE_P256_SIGNED=signed.txt asked p256::tests::cases_from_another
    outside.py p256-verify signed.txt

A line of `p256-wycheproof` is `public_key message signature valid|invalid der|p1363`:

    RATTLE_P256_WYCHEPROOF=w.txt asked p256::tests::wycheproof

(The files are `ecdsa_secp256r1_sha256_test.json` and `ecdsa_secp256r1_sha256_p1363_test.json`
in `testvectors_v1` of https://github.com/C2SP/wycheproof; they are not in this repository.
Put the two outputs in one file.)
"""
import json, os, random, struct, subprocess, sys, tempfile

def run(args, data=b""):
    return subprocess.run(args, input=data, capture_output=True, check=True).stdout

def stream(key, counter, nonce, data):
    iv = struct.pack("<I", counter) + nonce
    return run(["openssl", "enc", "-chacha20", "-K", key.hex(), "-iv", iv.hex()], data)

def poly(key, data):
    fd, name = tempfile.mkstemp()
    os.write(fd, data); os.close(fd)
    try:
        return bytes.fromhex(run(["openssl", "mac", "-macopt", "hexkey:" + key.hex(), "-in", name, "poly1305"]).decode().strip())
    finally:
        os.unlink(name)

def seal(key, nonce, aad, msg):
    otk = stream(key, 0, nonce, bytes(32))
    ct = stream(key, 1, nonce, msg) if msg else b""
    pad = lambda b: b + bytes(-len(b) % 16)
    return ct + poly(otk, pad(aad) + pad(ct) + struct.pack("<QQ", len(aad), len(ct)))

hexed = lambda b: b.hex() or "-"

# X25519 keys as DER: the fixed header of PKCS #8 and of SubjectPublicKeyInfo, then the 32 bytes.
X_PRIVATE = bytes.fromhex("302e020100300506032b656e04220420")
X_PUBLIC = bytes.fromhex("302a300506032b656e032100")
P = 2**255 - 19
# The seven encodings below 2^255 of the points of small order (RFC 7748 section 6.1).
SMALL_ORDER = [bytes.fromhex(h) for h in (
    "00" * 32, "01" + "00" * 31,
    "e0eb7a7c3b41b8ae1656e3faf19fc46ada098deb9c32b1fd866205165f49b800",
    "5f9c95bca3508c24b1d0b1559c83ef5b04445cc4581c8e86d8224eddd09f1157",
    "ec" + "ff" * 30 + "7f", "ed" + "ff" * 30 + "7f", "ee" + "ff" * 30 + "7f")]

def with_file(data, then):
    fd, name = tempfile.mkstemp()
    os.write(fd, data); os.close(fd)
    try:
        return then(name)
    finally:
        os.unlink(name)

def x_public(secret):
    """OpenSSL's public key of a secret."""
    der = with_file(X_PRIVATE + secret, lambda n: run(["openssl", "pkey", "-inform", "DER", "-in", n, "-pubout", "-outform", "DER"]))
    assert der[:len(X_PUBLIC)] == X_PUBLIC
    return der[len(X_PUBLIC):]

def x_shared(secret, peer):
    """What OpenSSL derives, or None if it refuses (an all-zero result)."""
    def derive(mine, theirs):
        return subprocess.run(["openssl", "pkeyutl", "-derive", "-keyform", "DER", "-inkey", mine,
                               "-peerform", "DER", "-peerkey", theirs], capture_output=True)
    done = with_file(X_PRIVATE + secret, lambda mine: with_file(X_PUBLIC + peer, lambda theirs: derive(mine, theirs)))
    return done.stdout if done.returncode == 0 else None

def runs(rng):
    """32 bytes of runs of 0 and 255, the cases where carries happen."""
    return bytes(rng.choice([0, 255, rng.randrange(256)]) for _ in range(32))

def make_x25519(count, seed):
    rng = random.Random(seed)
    refused = 0
    for _ in range(count):
        secret = rng.randbytes(32) if rng.random() < 0.9 else runs(rng)
        kind = rng.random()
        if kind < 0.45:
            peer = rng.randbytes(32)  # any 32 bytes, the top bit too
        elif kind < 0.65:
            peer = x_public(rng.randbytes(32))
        elif kind < 0.75:
            peer = runs(rng)
        elif kind < 0.85:  # p + j, with and without the top bit: the same number
            peer = (P + rng.randrange(0, 19)).to_bytes(32, "little")
            if rng.random() < 0.5:
                peer = peer[:31] + bytes([peer[31] | 128])
        elif kind < 0.95:  # a point of small order, with or without the top bit
            peer = bytearray(rng.choice(SMALL_ORDER))
            peer[31] |= rng.choice([0, 128])
            peer = bytes(peer)
        else:
            peer = bytes([9]) + bytes(31)
        shared = x_shared(secret, peer)
        refused += shared is None
        print(secret.hex(), peer.hex(), shared.hex() if shared else "-")
    print("x25519: %d cases, %d refused" % (count, refused), file=sys.stderr)

def make_x25519_wycheproof(path):
    import json
    with open(path) as f:
        data = json.load(f)
    count = zero = 0
    for group in data["testGroups"]:
        if group["curve"] != "curve25519":
            continue
        for t in group["tests"]:
            if len(t["public"]) != 64 or len(t["private"]) != 64:
                raise SystemExit("a key of another length: %s" % t["tcId"])
            # "valid" and "acceptable" cases are all kept: a library may refuse an
            # "acceptable" one, but shared_secret computes it, except the all-zero
            # result. No case is "invalid".
            if t["result"] not in ("valid", "acceptable"):
                raise SystemExit("a case to decide by hand: %s" % t["tcId"])
            is_zero = t["shared"] == "00" * 32
            print(t["private"], t["public"], "-" if is_zero else t["shared"])
            count += 1
            zero += is_zero
    print("wycheproof x25519: %d cases, %d with an all-zero result" % (count, zero), file=sys.stderr)

N = 0xFFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551


def p256_key(secret):
    from cryptography.hazmat.primitives.asymmetric import ec
    return ec.derive_private_key(int.from_bytes(secret, "big"), ec.SECP256R1())


def p256_public(key):
    from cryptography.hazmat.primitives.serialization import Encoding, PublicFormat
    return key.public_key().public_bytes(Encoding.X962, PublicFormat.UncompressedPoint)


def make_p256_random(count, seed):
    """Keys and messages, with the public key, the deterministic signature of OpenSSL and a
    second signature of it with a random nonce (so that the one we verify is not our own
    kind). Needs OpenSSL 3.2 or later for the deterministic signature (`cryptography` 43)."""
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec
    rng = random.Random(seed)
    edge = [1, 2, N - 1, N - 2, 2**255, 2**128, 2**255 - 1, 0xFFFFFFFF00000000FFFFFFFFFFFFFFFF]
    for i in range(count):
        if i < len(edge):
            d = edge[i]
        elif rng.random() < 0.1:  # leading zero bytes and runs
            d = int.from_bytes(bytes(rng.choice([0, 0, 255, rng.randrange(256)]) for _ in range(32)), "big")
            if not 1 <= d < N:
                d = rng.randrange(1, N)
        else:
            d = rng.randrange(1, N)
        secret = d.to_bytes(32, "big")
        kind = rng.random()
        n = rng.randrange(0, 40) if kind < 0.6 else rng.randrange(0, 300) if kind < 0.95 else rng.randrange(0, 5000)
        msg = rng.randbytes(n)
        key = p256_key(secret)
        sig = key.sign(msg, ec.ECDSA(hashes.SHA256(), deterministic_signing=True))
        randomized = key.sign(msg, ec.ECDSA(hashes.SHA256()))
        print(secret.hex(), hexed(msg), p256_public(key).hex(), sig.hex(), randomized.hex())
    print("p256: %d cases" % count, file=sys.stderr)


def verify_p256_signed(path):
    """Every line `public_key message der` of our signatures has to verify under OpenSSL,
    and a copy with one bit of the message flipped must not."""
    from cryptography.exceptions import InvalidSignature
    from cryptography.hazmat.primitives import hashes
    from cryptography.hazmat.primitives.asymmetric import ec
    good = bad = 0
    with open(path) as f:
        for n, line in enumerate(f):
            pub, msg, sig = line.split()
            key = ec.EllipticCurvePublicKey.from_encoded_point(ec.SECP256R1(), bytes.fromhex(pub))
            msg = b"" if msg == "-" else bytes.fromhex(msg)
            key.verify(bytes.fromhex(sig), msg, ec.ECDSA(hashes.SHA256()))
            good += 1
            flipped = bytearray(msg + b"\0")
            flipped[len(msg) // 2] ^= 1
            try:
                key.verify(bytes.fromhex(sig), bytes(flipped), ec.ECDSA(hashes.SHA256()))
                raise SystemExit("line %d: a changed message verified" % (n + 1))
            except InvalidSignature:
                bad += 1
    print("p256: %d signatures verified by OpenSSL, %d changed messages refused" % (good, bad))


def p256_nonces(key_hex, digest_hex, count):
    """The first `count` candidates for `k` of RFC 6979 section 3.2 (SHA-256, P-256), made
    here from `hmac` alone and without any code of the crate: the answers that the test
    `rfc6979_nonces_signatures_and_the_retry_rules` has for the retries and for a hash
    from n up. A candidate that is rejected is followed by `K = HMAC(K, V || 0x00)`,
    `V = HMAC(K, V)`; here every candidate is treated as rejected."""
    import hashlib
    import hmac

    def h(k, m):
        return hmac.new(k, m, hashlib.sha256).digest()

    z = int(digest_hex, 16)
    z = z - N if z >= N else z  # bits2octets: reduced mod n
    x, zb = bytes.fromhex(key_hex), z.to_bytes(32, "big")
    v, k = b"\x01" * 32, b"\x00" * 32
    k = h(k, v + b"\x00" + x + zb)
    v = h(k, v)
    k = h(k, v + b"\x01" + x + zb)
    v = h(k, v)
    for _ in range(count):
        v = h(k, v)
        print(v.hex())
        k = h(k, v + b"\x00")
        v = h(k, v)


def make_p256_wycheproof(path, form):
    """Lines `public_key message signature valid|invalid der|p1363`, `form` being the encoding
    of the file (`ecdsa_secp256r1_sha256_test.json` is der, `..._p1363_test.json` is p1363)."""
    if form not in ("der", "p1363"):
        raise SystemExit("the form is der or p1363")
    with open(path) as f:
        data = json.load(f)
    count = valid = 0
    for group in data["testGroups"]:
        if group["publicKey"]["curve"] != "secp256r1" or group["sha"] != "SHA-256":
            raise SystemExit("a group of another curve or hash: decide by hand")
        pub = group["publicKey"]["uncompressed"]
        if len(pub) != 130:
            raise SystemExit("a public key of another length: decide by hand")
        for t in group["tests"]:
            if t["result"] not in ("valid", "invalid"):
                raise SystemExit("a case marked %s: decide by hand: %s" % (t["result"], t["tcId"]))
            print(pub, t["msg"] or "-", t["sig"] or "-", t["result"], form)
            count += 1
            valid += t["result"] == "valid"
    print("wycheproof ecdsa: %d cases, %d valid" % (count, valid), file=sys.stderr)


def make_gcm(count, seed):
    from cryptography.hazmat.primitives.ciphers.aead import AESGCM
    rng = random.Random(seed)
    edge = [0, 1, 15, 16, 17, 63, 64, 65, 255, 256, 4095, 4096, 4097, 16384, 70000]
    for i in range(count):
        key, nonce = rng.randbytes(rng.choice([16, 32])), rng.randbytes(12)
        n = edge[i % len(edge)] if i % 3 == 0 else rng.randrange(0, 700)
        msg = rng.randbytes(n)
        aad = rng.randbytes(rng.choice([0, 5, 16, rng.randrange(0, 100)]))
        sealed = AESGCM(key).encrypt(nonce, msg, aad or None)
        print(hexed(key), hexed(nonce), hexed(aad), hexed(msg), hexed(sealed), "valid")
        if i % 4 == 0:
            bad = bytearray(sealed)
            bad[rng.randrange(len(bad))] ^= 1 << rng.randrange(8)
            print(hexed(key), hexed(nonce), hexed(aad), "-", hexed(bytes(bad)), "invalid")


if sys.argv[1:2] == ["p256-random"]:
    make_p256_random(int(sys.argv[2]), int(sys.argv[3]))
    sys.exit(0)
if sys.argv[1:2] == ["p256-verify"]:
    verify_p256_signed(sys.argv[2])
    sys.exit(0)
if sys.argv[1:2] == ["p256-nonces"]:
    p256_nonces(sys.argv[2], sys.argv[3], int(sys.argv[4]))
    sys.exit(0)
if sys.argv[1:2] == ["p256-wycheproof"]:
    make_p256_wycheproof(sys.argv[2], sys.argv[3])
    sys.exit(0)
if sys.argv[1:2] == ["gcm"]:
    make_gcm(int(sys.argv[2]), int(sys.argv[3]))
    sys.exit(0)
if sys.argv[1:2] == ["x25519"]:
    make_x25519(int(sys.argv[2]), int(sys.argv[3]))
    sys.exit(0)
if sys.argv[1:2] == ["x25519-wycheproof"]:
    make_x25519_wycheproof(sys.argv[2])
    sys.exit(0)
rng = random.Random(int(sys.argv[2]))
edge = [0, 1, 15, 16, 17, 63, 64, 65, 127, 128, 129, 255, 256, 1023, 4096, 16384]
for i in range(int(sys.argv[1])):
    key, nonce = rng.randbytes(32), rng.randbytes(12)
    n = edge[i % len(edge)] if i % 3 == 0 else rng.randrange(0, 700)
    msg = rng.randbytes(n) if rng.random() < 0.8 else bytes([rng.choice([0, 255])]) * n
    aad = rng.randbytes(rng.choice([0, 5, 12, rng.randrange(0, 100)]))
    sealed = seal(key, nonce, aad, msg)
    print(hexed(key), hexed(nonce), hexed(aad), hexed(msg), hexed(sealed), "valid")
    if i % 4 == 0:
        bad, bad_aad = bytearray(sealed), bytearray(aad)
        if aad and rng.random() < 0.3:
            bad_aad[rng.randrange(len(aad))] ^= 1 << rng.randrange(8)
        else:
            bad[rng.randrange(len(bad))] ^= 1 << rng.randrange(8)
        print(hexed(key), hexed(nonce), hexed(bytes(bad_aad)), "-", hexed(bytes(bad)), "invalid")
