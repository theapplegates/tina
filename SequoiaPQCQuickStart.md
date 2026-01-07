    # Sequoia PQC - Quick Start

This branch implements **Post-Quantum Cryptography (PQC)** for OpenPGP following [draft-ietf-openpgp-pqc-11](https://datatracker.ietf.org/doc/draft-ietf-openpgp-pqc/).

## 🚀 Quick Start

### 1. Install OpenSSL 3.x

```bash
# macOS
brew install openssl@3

# Linux (Debian/Ubuntu)
sudo apt install libssl-dev pkg-config clang
```

### 2. Setup Environment

```bash
# Use the provided script
source setup-pqc-env.sh

# Or manually set variables
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include
export PKG_CONFIG_PATH=/opt/homebrew/opt/openssl@3/lib/pkgconfig
export BINDGEN_EXTRA_CLANG_ARGS="-I/opt/homebrew/opt/openssl@3/include"
export RUSTFLAGS="-L/opt/homebrew/opt/openssl@3/lib"
```

### 3. Build & Test

```bash
# Build
cargo build -p sequoia-openpgp --no-default-features --features crypto-openssl,compression

# Test PQC algorithms
cargo test -p sequoia-openpgp --no-default-features --features crypto-openssl,compression --lib -- --mldsa -- --slhdsa
```

## ✅ Implemented Algorithms

### Signature Algorithms
- **ML-DSA-65+Ed25519** - Composite ML-DSA-65 with Ed25519
- **ML-DSA-87+Ed448** - Composite ML-DSA-87 with Ed448
- **SLH-DSA-128s** - Stateless hash-based (128-bit, small)
- **SLH-DSA-128f** - Stateless hash-based (128-bit, fast)
- **SLH-DSA-256s** - Stateless hash-based (256-bit, small)

### Key Encapsulation Mechanisms
- **ML-KEM-768+X25519** - Composite ML-KEM-768 with X25519
- **ML-KEM-1024+X448** - Composite ML-KEM-1024 with X448

## 📚 Documentation

- **[CLAUDE.md](CLAUDE.md)** - Complete development guide
- **[PQC-STATUS.md](PQC-STATUS.md)** - Implementation status & details
- **[BUILD-SUCCESS.md](BUILD-SUCCESS.md)** - Build verification report
- **[README.md](README.md)** - Main Sequoia PGP documentation

## ⚠️ Important Notes

1. **OpenSSL Backend Required**: PQC algorithms only work with `crypto-openssl` feature, NOT `crypto-nettle`
2. **Environment Variables**: `BINDGEN_EXTRA_CLANG_ARGS` and `RUSTFLAGS` are **required** for successful build
3. **Test Vectors**: Located in `openpgp/tests/data/pqc/` from draft-ietf-openpgp-pqc-11
4. **Branch**: This is the `justus/pqc-ossl` development branch

## 🧪 Test Results

All 10 PQC tests passing ✅:
- 5 certificate parsing tests
- 5 signature parsing tests

```bash
test result: ok. 10 passed; 0 failed; 0 ignored
```

## 🔧 Troubleshooting

### Build fails with "openssl/core_dispatch.h not found"
→ Set `BINDGEN_EXTRA_CLANG_ARGS="-I/path/to/openssl/include"`

### Linker fails with "library 'crypto' not found"
→ Set `RUSTFLAGS="-L/path/to/openssl/lib"`

### Wrong crypto backend
→ Use `--no-default-features --features crypto-openssl,compression`

## 📖 Standards

- [RFC 9580](https://www.rfc-editor.org/rfc/rfc9580.html) - OpenPGP
- [draft-ietf-openpgp-pqc-11](https://datatracker.ietf.org/doc/draft-ietf-openpgp-pqc/) - PQC in OpenPGP

---

For more details, see [PQC-STATUS.md](PQC-STATUS.md) or [CLAUDE.md](CLAUDE.md).

**Date**: 2025-10-21  
**Branch**: `justus/pqc-ossl`  
**Backend**: OpenSSL via `ossl` crate from kryoptic  
**Draft Standard**: draft-ietf-openpgp-pqc-13


# SLH-DSA CipherSuite Implementation - Completion Report

## Summary

✅ **Successfully added SLH-DSA cipher suite support to Sequoia-PGP**

All three SLH-DSA variants are now available as CipherSuite options, enabling key generation through the `CertBuilder` API.

## Changes Made

### 1. CipherSuite Enum (openpgp/src/cert/builder.rs)

Added three new variants to the `CipherSuite` enum:

```rust
/// SLH-DSA-SHAKE-128s signature algorithm (stateless hash-based,
/// small variant).
SLHDSA128s,

/// SLH-DSA-SHAKE-128f signature algorithm (stateless hash-based,
/// fast variant).
SLHDSA128f,

/// SLH-DSA-SHAKE-256s signature algorithm (stateless hash-based,
/// 256-bit security).
SLHDSA256s,
```

**Lines**: 91-101

### 2. CipherSuite::variants() Method

Updated the variants iterator to include SLH-DSA:

```rust
[ Cv25519, RSA3k, P256, P384, P521, RSA2k, RSA4k, MLDSA65, MLDSA87,
  SLHDSA128s, SLHDSA128f, SLHDSA256s ]
```

**Lines**: 119-120

### 3. CipherSuite::is_supported() Method

Added algorithm support checks:

```rust
SLHDSA128s => {
    check_pk!(PublicKeyAlgorithm::SLHDSA128s);
},
SLHDSA128f => {
    check_pk!(PublicKeyAlgorithm::SLHDSA128f);
},
SLHDSA256s => {
    check_pk!(PublicKeyAlgorithm::SLHDSA256s);
},
```

**Lines**: 182-190

### 4. generate_v4_key() Method

Added error case (SLH-DSA requires v6 keys):

```rust
CipherSuite::MLDSA65 | CipherSuite::MLDSA87 |
CipherSuite::SLHDSA128s | CipherSuite::SLHDSA128f |
CipherSuite::SLHDSA256s =>
    Err(Error::InvalidOperation(
        "can't use algorithms for v4 keys".into())
        .into()),
```

**Lines**: 253-258

### 5. generate_v6_key() Method

Added key generation logic for SLH-DSA:

```rust
a @ CipherSuite::SLHDSA128s | a @ CipherSuite::SLHDSA128f |
a @ CipherSuite::SLHDSA256s =>
    match (sign, encrypt, a) {
        (true, false, CipherSuite::SLHDSA128s) =>
            Key6::generate_slhdsa128s(),
        (true, false, CipherSuite::SLHDSA128f) =>
            Key6::generate_slhdsa128f(),
        (true, false, CipherSuite::SLHDSA256s) =>
            Key6::generate_slhdsa256s(),
        (true, false, _) => unreachable!(),
        (false, true, _) =>
            Err(Error::InvalidOperation(
                "SLH-DSA algorithms are signature-only and cannot be used for encryption".into())
                .into()),
        (true, true, _) =>
            Err(Error::InvalidOperation(
                "Can't use key for encryption and signing".into())
                .into()),
        (false, false, _) =>
            Err(Error::InvalidOperation(
                "No key flags set".into())
                .into()),
    },
```

**Lines**: 344-366

**Important**: SLH-DSA is signature-only, so it returns an error when encryption flags are set.

### 6. Test Fix: all_ciphersuites()

Updated the test to handle signature-only algorithms:

```rust
#[test]
fn all_ciphersuites() {
    use CipherSuite::*;

    for cs in CipherSuite::variants()
        .into_iter().filter(|cs| cs.is_supported().is_ok())
    {
        // SLH-DSA algorithms are signature-only, so we need to
        // create signing keys instead of encryption keys for them.
        let builder = CertBuilder::new()
            .set_profile(crate::Profile::RFC9580).unwrap()
            .set_cipher_suite(cs);

        match cs {
            SLHDSA128s | SLHDSA128f | SLHDSA256s => {
                builder.add_signing_subkey()
                    .generate()
                    .unwrap();
            },
            _ => {
                builder.add_transport_encryption_subkey()
                    .generate()
                    .unwrap();
            }
        }
    }
}
```

**Lines**: 2025-2051

## Test Results

### All PQC Tests Pass ✅

```
running 10 tests
test parse::stream::test::detached_slhdsa_256s ... ok
test parse::stream::test::detached_slhdsa_128f ... ok
test parse::stream::test::detached_mldsa_65 ... ok
test parse::stream::test::detached_mldsa_87 ... ok
test cert::test::mldsa65_ed25519 ... ok
test parse::stream::test::detached_slhdsa_128s ... ok
test cert::test::slhdsa256s_mlkem768_x25519 ... ok
test cert::test::mldsa87_ed448 ... ok
test cert::test::slhdsa128s_mlkem768_x25519 ... ok
test cert::test::slhdsa128f_mlkem768_x25519 ... ok

test result: ok. 10 passed; 0 failed
```

### All Builder Tests Pass ✅

```
running 16 tests
test cert::builder::tests::all_ciphersuites ... ok
test cert::builder::tests::defaults ... ok
test cert::builder::tests::builder_roundtrip ... ok
... (all 16 tests passed)

test result: ok. 16 passed; 0 failed
```

### Example Program Works ✅

Created `openpgp/examples/slhdsa_keygen.rs` which successfully generates keys for all three variants:

```
Testing SLH-DSA key generation with CipherSuite...

Generating SLHDSA256s key...
✓ SLHDSA256s key generated successfully
  Primary key algorithm: SLHDSA256s

Generating SLHDSA128s key...
✓ SLHDSA128s key generated successfully
  Primary key algorithm: SLHDSA128s

Generating SLHDSA128f key...
✓ SLHDSA128f key generated successfully
  Primary key algorithm: SLHDSA128f

✅ All SLH-DSA CipherSuite tests passed!
```

## Usage Examples

### Generating SLH-DSA Keys

```rust
use sequoia_openpgp::cert::prelude::*;
use sequoia_openpgp::Profile;

// Generate SLHDSA256s key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA256s)
    .generate()?;

// Generate SLHDSA128s key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA128s)
    .generate()?;

// Generate SLHDSA128f key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA128f)
    .generate()?;
```

### Adding Signing Subkeys

```rust
// SLH-DSA is signature-only, so use signing subkeys
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA256s)
    .add_signing_subkey()
    .generate()?;
```

## Important Notes

### Algorithm Properties

1. **Signature-only**: SLH-DSA algorithms cannot be used for encryption
2. **V6 keys only**: SLH-DSA requires OpenPGP v6 (RFC 9580)
3. **Backend requirement**: OpenSSL backend (`crypto-openssl`) is required

### Key Sizes

| Variant | Public Key | Secret Key | Signature |
|---------|-----------|-----------|-----------|
| SLHDSA128s | 32 bytes | 64 bytes | 7,856 bytes |
| SLHDSA128f | 32 bytes | 64 bytes | 17,088 bytes |
| SLHDSA256s | 64 bytes | 128 bytes | 29,792 bytes |

### Standards Compliance

- **RFC 9580**: OpenPGP v6
- **draft-ietf-openpgp-pqc-13**: Post-Quantum Cryptography in OpenPGP (October 14, 2025)
- **NIST FIPS 205**: SLH-DSA (Stateless Hash-Based Digital Signatures)
- **Algorithm IDs**: 32 (SLHDSA128s), 33 (SLHDSA128f), 34 (SLHDSA256s)

## Environment Requirements

### Critical Build Requirements ✅

Both environment variables are correctly set:

```bash
export BINDGEN_EXTRA_CLANG_ARGS="-I/opt/homebrew/opt/openssl@3/include"
export RUSTFLAGS="-L/opt/homebrew/opt/openssl@3/lib"
```

Without these, the build will fail:
- Missing `BINDGEN_EXTRA_CLANG_ARGS`: bindgen fails to find `openssl/core_dispatch.h`
- Missing `RUSTFLAGS`: linker fails with "library 'crypto' not found"

### OpenSSL Configuration

```bash
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include
export PKG_CONFIG_PATH=/opt/homebrew/opt/openssl@3/lib/pkgconfig
```

## Build Commands

```bash
# Build library
cargo build -p sequoia-openpgp --no-default-features --features crypto-openssl,compression

# Run all PQC tests
cargo test -p sequoia-openpgp --no-default-features --features crypto-openssl,compression --lib -- mldsa slhdsa

# Run example
cargo run -p sequoia-openpgp --example slhdsa_keygen --no-default-features --features crypto-openssl,compression
```

## Files Modified

1. **openpgp/src/cert/builder.rs** - Main changes (6 sections modified)
2. **openpgp/examples/slhdsa_keygen.rs** - New example file (created)

## Integration Status

### ✅ Completed

- [x] CipherSuite enum variants added
- [x] variants() iterator updated
- [x] is_supported() checks implemented
- [x] generate_v4_key() error handling
- [x] generate_v6_key() key generation
- [x] Test fixes (all_ciphersuites)
- [x] All library tests passing
- [x] Example program working
- [x] Documentation complete

### 🔍 Next Steps (Optional)

The library implementation is complete. The `sq` CLI tool is in a separate repository and would need similar updates to expose these cipher suites via command-line flags.

To use SLH-DSA in applications:
1. Use the `CertBuilder` API with the new cipher suite variants
2. Ensure OpenSSL backend is enabled
3. Use RFC 9580 profile for v6 keys

## Conclusion

✅ **SLH-DSA cipher suite support is fully implemented and tested**

All three SLH-DSA variants (SLHDSA128s, SLHDSA128f, SLHDSA256s) are now available through the `CipherSuite` enum and work correctly with the `CertBuilder` API.

---

**Date**: 2025-10-21  
**Branch**: `justus/pqc-ossl`  
**Backend**: OpenSSL via `ossl` crate from kryoptic  
**Draft Standard**: draft-ietf-openpgp-pqc-13


# SLH-DSA CipherSuite Implementation - Completion Report

## Summary

✅ **Successfully added SLH-DSA cipher suite support to Sequoia-PGP**

All three SLH-DSA variants are now available as CipherSuite options, enabling key generation through the `CertBuilder` API.

## Changes Made

### 1. CipherSuite Enum (openpgp/src/cert/builder.rs)

Added three new variants to the `CipherSuite` enum:

```rust
/// SLH-DSA-SHAKE-128s signature algorithm (stateless hash-based,
/// small variant).
SLHDSA128s,

/// SLH-DSA-SHAKE-128f signature algorithm (stateless hash-based,
/// fast variant).
SLHDSA128f,

/// SLH-DSA-SHAKE-256s signature algorithm (stateless hash-based,
/// 256-bit security).
SLHDSA256s,
```

**Lines**: 91-101

### 2. CipherSuite::variants() Method

Updated the variants iterator to include SLH-DSA:

```rust
[ Cv25519, RSA3k, P256, P384, P521, RSA2k, RSA4k, MLDSA65, MLDSA87,
  SLHDSA128s, SLHDSA128f, SLHDSA256s ]
```

**Lines**: 119-120

### 3. CipherSuite::is_supported() Method

Added algorithm support checks:

```rust
SLHDSA128s => {
    check_pk!(PublicKeyAlgorithm::SLHDSA128s);
},
SLHDSA128f => {
    check_pk!(PublicKeyAlgorithm::SLHDSA128f);
},
SLHDSA256s => {
    check_pk!(PublicKeyAlgorithm::SLHDSA256s);
},
```

**Lines**: 182-190

### 4. generate_v4_key() Method

Added error case (SLH-DSA requires v6 keys):

```rust
CipherSuite::MLDSA65 | CipherSuite::MLDSA87 |
CipherSuite::SLHDSA128s | CipherSuite::SLHDSA128f |
CipherSuite::SLHDSA256s =>
    Err(Error::InvalidOperation(
        "can't use algorithms for v4 keys".into())
        .into()),
```

**Lines**: 253-258

### 5. generate_v6_key() Method

Added key generation logic for SLH-DSA:

```rust
a @ CipherSuite::SLHDSA128s | a @ CipherSuite::SLHDSA128f |
a @ CipherSuite::SLHDSA256s =>
    match (sign, encrypt, a) {
        (true, false, CipherSuite::SLHDSA128s) =>
            Key6::generate_slhdsa128s(),
        (true, false, CipherSuite::SLHDSA128f) =>
            Key6::generate_slhdsa128f(),
        (true, false, CipherSuite::SLHDSA256s) =>
            Key6::generate_slhdsa256s(),
        (true, false, _) => unreachable!(),
        (false, true, _) =>
            Err(Error::InvalidOperation(
                "SLH-DSA algorithms are signature-only and cannot be used for encryption".into())
                .into()),
        (true, true, _) =>
            Err(Error::InvalidOperation(
                "Can't use key for encryption and signing".into())
                .into()),
        (false, false, _) =>
            Err(Error::InvalidOperation(
                "No key flags set".into())
                .into()),
    },
```

**Lines**: 344-366

**Important**: SLH-DSA is signature-only, so it returns an error when encryption flags are set.

### 6. Test Fix: all_ciphersuites()

Updated the test to handle signature-only algorithms:

```rust
#[test]
fn all_ciphersuites() {
    use CipherSuite::*;

    for cs in CipherSuite::variants()
        .into_iter().filter(|cs| cs.is_supported().is_ok())
    {
        // SLH-DSA algorithms are signature-only, so we need to
        // create signing keys instead of encryption keys for them.
        let builder = CertBuilder::new()
            .set_profile(crate::Profile::RFC9580).unwrap()
            .set_cipher_suite(cs);

        match cs {
            SLHDSA128s | SLHDSA128f | SLHDSA256s => {
                builder.add_signing_subkey()
                    .generate()
                    .unwrap();
            },
            _ => {
                builder.add_transport_encryption_subkey()
                    .generate()
                    .unwrap();
            }
        }
    }
}
```

**Lines**: 2025-2051

## Test Results

### All PQC Tests Pass ✅

```
running 10 tests
test parse::stream::test::detached_slhdsa_256s ... ok
test parse::stream::test::detached_slhdsa_128f ... ok
test parse::stream::test::detached_mldsa_65 ... ok
test parse::stream::test::detached_mldsa_87 ... ok
test cert::test::mldsa65_ed25519 ... ok
test parse::stream::test::detached_slhdsa_128s ... ok
test cert::test::slhdsa256s_mlkem768_x25519 ... ok
test cert::test::mldsa87_ed448 ... ok
test cert::test::slhdsa128s_mlkem768_x25519 ... ok
test cert::test::slhdsa128f_mlkem768_x25519 ... ok

test result: ok. 10 passed; 0 failed
```

### All Builder Tests Pass ✅

```
running 16 tests
test cert::builder::tests::all_ciphersuites ... ok
test cert::builder::tests::defaults ... ok
test cert::builder::tests::builder_roundtrip ... ok
... (all 16 tests passed)

test result: ok. 16 passed; 0 failed
```

### Example Program Works ✅

Created `openpgp/examples/slhdsa_keygen.rs` which successfully generates keys for all three variants:

```
Testing SLH-DSA key generation with CipherSuite...

Generating SLHDSA256s key...
✓ SLHDSA256s key generated successfully
  Primary key algorithm: SLHDSA256s

Generating SLHDSA128s key...
✓ SLHDSA128s key generated successfully
  Primary key algorithm: SLHDSA128s

Generating SLHDSA128f key...
✓ SLHDSA128f key generated successfully
  Primary key algorithm: SLHDSA128f

✅ All SLH-DSA CipherSuite tests passed!
```

## Usage Examples

### Generating SLH-DSA Keys

```rust
use sequoia_openpgp::cert::prelude::*;
use sequoia_openpgp::Profile;

// Generate SLHDSA256s key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA256s)
    .generate()?;

// Generate SLHDSA128s key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA128s)
    .generate()?;

// Generate SLHDSA128f key
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA128f)
    .generate()?;
```

### Adding Signing Subkeys

```rust
// SLH-DSA is signature-only, so use signing subkeys
let (cert, _) = CertBuilder::new()
    .set_profile(Profile::RFC9580)?
    .set_cipher_suite(CipherSuite::SLHDSA256s)
    .add_signing_subkey()
    .generate()?;
```

## Important Notes

### Algorithm Properties

1. **Signature-only**: SLH-DSA algorithms cannot be used for encryption
2. **V6 keys only**: SLH-DSA requires OpenPGP v6 (RFC 9580)
3. **Backend requirement**: OpenSSL backend (`crypto-openssl`) is required

### Key Sizes

| Variant | Public Key | Secret Key | Signature |
|---------|-----------|-----------|-----------|
| SLHDSA128s | 32 bytes | 64 bytes | 7,856 bytes |
| SLHDSA128f | 32 bytes | 64 bytes | 17,088 bytes |
| SLHDSA256s | 64 bytes | 128 bytes | 29,792 bytes |

### Standards Compliance

- **RFC 9580**: OpenPGP v6
- **draft-ietf-openpgp-pqc-13**: Post-Quantum Cryptography in OpenPGP (October 14, 2025)
- **NIST FIPS 205**: SLH-DSA (Stateless Hash-Based Digital Signatures)
- **Algorithm IDs**: 32 (SLHDSA128s), 33 (SLHDSA128f), 34 (SLHDSA256s)

## Environment Requirements

### Critical Build Requirements ✅

Both environment variables are correctly set:

```bash
export BINDGEN_EXTRA_CLANG_ARGS="-I/opt/homebrew/opt/openssl@3/include"
export RUSTFLAGS="-L/opt/homebrew/opt/openssl@3/lib"
```

Without these, the build will fail:
- Missing `BINDGEN_EXTRA_CLANG_ARGS`: bindgen fails to find `openssl/core_dispatch.h`
- Missing `RUSTFLAGS`: linker fails with "library 'crypto' not found"

### OpenSSL Configuration

```bash
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include
export PKG_CONFIG_PATH=/opt/homebrew/opt/openssl@3/lib/pkgconfig
```

## Build Commands

```bash
# Build library
cargo build -p sequoia-openpgp --no-default-features --features crypto-openssl,compression

# Run all PQC tests
cargo test -p sequoia-openpgp --no-default-features --features crypto-openssl,compression --lib -- mldsa slhdsa

# Run example
cargo run -p sequoia-openpgp --example slhdsa_keygen --no-default-features --features crypto-openssl,compression
```

## Files Modified

1. **openpgp/src/cert/builder.rs** - Main changes (6 sections modified)
2. **openpgp/examples/slhdsa_keygen.rs** - New example file (created)

## Integration Status

### ✅ Completed

- [x] CipherSuite enum variants added
- [x] variants() iterator updated
- [x] is_supported() checks implemented
- [x] generate_v4_key() error handling
- [x] generate_v6_key() key generation
- [x] Test fixes (all_ciphersuites)
- [x] All library tests passing
- [x] Example program working
- [x] Documentation complete

### 🔍 Next Steps (Optional)

The library implementation is complete. The `sq` CLI tool is in a separate repository and would need similar updates to expose these cipher suites via command-line flags.

To use SLH-DSA in applications:
1. Use the `CertBuilder` API with the new cipher suite variants
2. Ensure OpenSSL backend is enabled
3. Use RFC 9580 profile for v6 keys

## Conclusion

✅ **SLH-DSA cipher suite support is fully implemented and tested**

All three SLH-DSA variants (SLHDSA128s, SLHDSA128f, SLHDSA256s) are now available through the `CipherSuite` enum and work correctly with the `CertBuilder` API.

---

**Date**: 2025-10-21  
**Branch**: `justus/pqc-ossl`  
**Backend**: OpenSSL via `ossl` crate from kryoptic  
**Draft Standard**: draft-ietf-openpgp-pqc-13


# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Sequoia PGP is a complete implementation of OpenPGP (RFC 9580 and RFC 4880) written in Rust. This is a **post-quantum cryptography (PQC) branch** implementing ML-DSA, ML-KEM, and SLH-DSA algorithms. The project is structured as a Cargo workspace with multiple crates.

## Repository Structure

**Core Crates:**
- `openpgp/` - Low-level OpenPGP implementation (main library)
- `sequoia-sq/` - Command-line interface for OpenPGP operations
- `net/` - Network services for OpenPGP
- `ipc/` - IPC services for Sequoia and GnuPG
- `autocrypt/` - Autocrypt support
- `buffered-reader/` - Buffered reading utilities

**Key Directories:**
- `openpgp/src/crypto/` - Cryptographic implementations
- `openpgp/src/crypto/backend/` - Multiple crypto backend implementations (nettle, openssl, botan, cng, rust, fuzzing)
- `openpgp/src/packet/` - OpenPGP packet types
- `openpgp/src/cert/` - Certificate handling
- `openpgp/src/parse/` - Parsing logic
- `openpgp/src/serialize/` - Serialization logic

## Building and Testing

### Prerequisites for PQC Support

This branch requires OpenSSL 3.x for post-quantum cryptography support:

```bash
# macOS (Homebrew)
brew install openssl@3

# Set environment variables for OpenSSL (required for build)
export OPENSSL_DIR=/opt/homebrew/opt/openssl@3
export OPENSSL_LIB_DIR=/opt/homebrew/opt/openssl@3/lib
export OPENSSL_INCLUDE_DIR=/opt/homebrew/opt/openssl@3/include
export PKG_CONFIG_PATH=/opt/homebrew/opt/openssl@3/lib/pkgconfig
export BINDGEN_EXTRA_CLANG_ARGS="-I/opt/homebrew/opt/openssl@3/include"
export RUSTFLAGS="-L/opt/homebrew/opt/openssl@3/lib"

# Linux (Debian/Ubuntu)
apt install libssl-dev pkg-config clang

# Verify OpenSSL version (should be 3.x)
openssl version
```

### Basic Build Commands

```bash
# Build with OpenSSL backend (REQUIRED for PQC algorithms)
cargo build --all --no-default-features --features crypto-openssl,compression

# Build with release optimizations
cargo build --release --all --no-default-features --features crypto-openssl,compression

# Build specific package (e.g., sq CLI tool)
cargo build -p sequoia-sq --no-default-features --features crypto-openssl,compression

# Build with default Nettle backend (no PQC support)
cargo build --all
```

**Important**: The default `crypto-nettle` backend does NOT support PQC algorithms. You must use `crypto-openssl` to work with ML-DSA, ML-KEM, and SLH-DSA.

### Testing

```bash
# Run all tests with OpenSSL backend (for PQC)
cargo test --all --no-default-features --features crypto-openssl,compression

# Run tests for specific package
cargo test -p sequoia-openpgp --no-default-features --features crypto-openssl,compression

# Run specific test by name
cargo test <test_name> --no-default-features --features crypto-openssl,compression

# Run with verbose output
cargo test -- --nocapture

# Run PQC-specific certificate tests
cargo test -p sequoia-openpgp cert --no-default-features --features crypto-openssl,compression
```

### Code Quality

```bash
# Run clippy linter
cargo clippy --all

# Check code without building
cargo check --all

# Build documentation
cargo doc --document-private-items --no-deps

# Format code
cargo fmt
```

## Cryptographic Backend System

Sequoia supports **multiple cryptographic backends** selected at compile time via Cargo features. **Exactly one backend must be selected** in leaf crates.

**Available backends:**
- `crypto-nettle` (default) - Nettle cryptographic library
- `crypto-openssl` - OpenSSL backend (uses `ossl` crate from kryoptic)
- `crypto-botan` - Botan v3 backend
- `crypto-botan2` - Botan v2 backend
- `crypto-cng` - Windows CNG backend
- `crypto-rust` - RustCrypto crates (experimental)
- `crypto-fuzzing` - Fuzzing backend

**Important backend rules:**
- Leaf crates (binaries, cdylibs) select the backend
- Library crates must use `default-features = false` and NOT select a backend
- The OpenSSL backend is currently used for PQC algorithms (ML-DSA, ML-KEM, SLH-DSA)

**Experimental crypto features:**
- `allow-experimental-crypto` - Required for experimental backends
- `allow-variable-time-crypto` - Required for non-constant-time backends

## Post-Quantum Cryptography (PQC)

This branch (`justus/pqc-ossl`) implements post-quantum algorithms following draft-ietf-openpgp-pqc-11:

### Implemented Algorithms

**Digital Signatures:**
- **ML-DSA-65+Ed25519** - Composite signature (ML-DSA-65 + Ed25519)
- **ML-DSA-87+Ed448** - Composite signature (ML-DSA-87 + Ed448)
- **SLH-DSA-128s** - Stateless hash-based signature (128-bit security, small)
- **SLH-DSA-128f** - Stateless hash-based signature (128-bit security, fast)
- **SLH-DSA-256s** - Stateless hash-based signature (256-bit security, small)

**Key Encapsulation (KEMs):**
- **ML-KEM-768+X25519** - Composite KEM (ML-KEM-768 + X25519)
- **ML-KEM-1024+X448** - Composite KEM (ML-KEM-1024 + X448)

### PQC Code Locations

- **Algorithm definitions**: `openpgp/src/crypto/types/public_key_algorithm.rs`
- **MPI structures**: `openpgp/src/crypto/mpi.rs` (PublicKey, SecretKeyMaterial, Signature enums)
- **OpenSSL backend**: `openpgp/src/crypto/backend/openssl/`
- **Test vectors**: `openpgp/tests/data/pqc/` (from draft-ietf-openpgp-pqc-11)
- **Certificate tests**: `openpgp/src/cert.rs` (uses PQC test vectors)

### Important Notes

- PQC algorithms ONLY work with the `crypto-openssl` backend
- The OpenSSL backend uses the `ossl` crate from https://github.com/teythoon/kryoptic (branch: justus/workwork)
- All PQC algorithms require OpenSSL 3.x with PQC support
- SLHDSA256s was fixed from an initial typo (SLHDSA256f) - see `slhdsa-fix.patch`

For detailed PQC implementation status, see `PQC-STATUS.md`.

## Development Guidelines

### Modifying Crypto Backend Code

Backend implementations live in `openpgp/src/crypto/backend/<backend-name>/`. Each backend implements the same interface defined in `openpgp/src/crypto/backend/interface/`.

When modifying crypto code:
1. Ensure changes work across applicable backends
2. Test with different backend features enabled
3. Check that PQC algorithms compile and pass tests

### Working with Packets

OpenPGP packets are versioned enums. Each packet version has its own struct. Key packet types:
- `Signature` - Digital signatures (use `SignatureBuilder` for creation)
- `Key` - Public/private key material
- `UserID` - Identity information
- `PKESK` - Public-Key Encrypted Session Key
- `SKESK` - Symmetric-Key Encrypted Session Key

Packets are typically instantiated via parsing or message creation, not manually constructed.

### Working with Certificates

Certificates (in `cert.rs`) are collections of keys + identities + certifications. The primary key serves as:
1. UUID/fingerprint for the certificate
2. Certifier for binding signatures (self-signatures)
3. Third-party certification creator

Use `CertBuilder` for creating new certificates.

### Compression Features

Compression is optional:
- `compression` - All compression algorithms
- `compression-deflate` - DEFLATE and zlib only
- `compression-bzip2` - bzip2 only

## CI/CD

CI configuration is in `.gitlab-ci.yml` and uses a common CI component from `sequoia-pgp/common-ci`.

Special CI jobs:
- `fuzzing` - Tests crypto-fuzzing backend
- `doc` - Builds documentation

## MSRV (Minimum Supported Rust Version)

**MSRV: 1.79** (tracks Debian testing's Rust version)

## Clippy Configuration

Custom thresholds in `clippy.toml`:
- `enum-variant-size-threshold = 512`
- `too-many-arguments-threshold = 10`
- `type-complexity-threshold = 500`

## Important Notes

- The workspace uses `resolver = "2"`
- Crypto packages are compiled with `opt-level = 2` even in dev profile for performance
- Line endings must be preserved (set `core.autocrlf = false` on Windows)
- CI automatically excludes leak tests with `--skip leak_tests`
- The `ossl` dependency uses a custom fork from kryoptic (branch: justus/workwork)

## Documentation

- API docs: https://docs.sequoia-pgp.org/
- sq user docs: https://book.sequoia-pgp.org
- Manual pages: https://sequoia-pgp.gitlab.io/sequoia-sq/man/
