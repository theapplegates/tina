use sequoia_openpgp as openpgp;
use openpgp::cert::prelude::*;
use openpgp::Profile;

fn main() -> openpgp::Result<()> {
    println!("Generating PQC key with SLHDSA256s_MLKEM1024_X448 cipher suite...\n");

    // Generate the certificate using the new cipher suite
    let (cert, _revocation) = CertBuilder::new()
        .add_userid("Paul Applegate <me@paulapplegate.com>")
        .set_profile(Profile::RFC9580)?  // V6 profile required for PQC
        .set_cipher_suite(CipherSuite::SLHDSA256s_MLKEM1024_X448)
        .add_signing_subkey()
        .add_storage_encryption_subkey()
        .generate()?;

    println!("✅ Successfully generated V6 certificate!\n");

    // Display certificate information
    println!("Certificate Details:");
    println!("  Fingerprint: {}", cert.fingerprint());
    println!("  Primary key: {}", cert.primary_key().key().pk_algo());

    // Display subkeys
    for (i, ka) in cert.keys().subkeys().enumerate() {
        println!("  Subkey {}: {}",
            i + 1,
            ka.key().pk_algo()
        );
    }

    println!("\n✅ Key generation successful!");
    println!("\nThis certificate uses:");
    println!("  - SLHDSA256s for signing (quantum-resistant)");
    println!("  - MLKEM1024_X448 for encryption (hybrid quantum-resistant)");

    Ok(())
}
