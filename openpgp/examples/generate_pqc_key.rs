use sequoia_openpgp as openpgp;
use openpgp::cert::prelude::*;
use openpgp::serialize::Serialize;
use openpgp::armor::{Writer, Kind};
use openpgp::Profile;
use std::fs::File;

fn main() -> openpgp::Result<()> {
    // Configuration
    let name = "Paul Applegate";
    let email = "me@paulapplegate.com";
    let userid = format!("{} <{}>", name, email);

    println!("Generating Post-Quantum key for {}...\n", userid);

    // Generate the certificate
    let (cert, _revocation) = CertBuilder::new()
        .add_userid(userid.as_str())
        .set_profile(Profile::RFC9580)?  // V6 profile required for PQC
        .set_cipher_suite(CipherSuite::SLHDSA256s_MLKEM1024_X448)
        .add_signing_subkey()
        .add_storage_encryption_subkey()
        .generate()?;

    let fingerprint = cert.fingerprint();
    let created = cert.primary_key().key().creation_time();

    // Format fingerprint with spaces every 4 chars
    let fp_str = fingerprint.to_string();
    let fp_formatted: String = fp_str.chars()
        .collect::<Vec<char>>()
        .chunks(4)
        .map(|chunk| chunk.iter().collect::<String>())
        .collect::<Vec<String>>()
        .join(" ");

    println!("✅ Certificate generated successfully!\n");
    println!("Details:");
    println!("  User-ID: {}", name);
    println!("  Email: {}", email);
    println!("  Created: {:?}", created);
    println!("  Type: Post-Quantum Hybrid (SLHDSA256s + MLKEM1024_X448)");
    println!("  Fingerprint: {}\n", fp_formatted);

    // Save secret key with detailed headers
    let secret_filename = format!("{}_secret.asc", name.replace(" ", "_"));
    let mut secret_file = File::create(&secret_filename)?;

    {
        let mut writer = Writer::with_headers(
            &mut secret_file,
            Kind::SecretKey,
            vec![
                ("Comment", format!("User-ID:    {}", name).as_str()),
                ("Comment", format!("a.k.a.:    {}", email).as_str()),
                ("Comment", format!("Created:    {:?}", created).as_str()),
                ("Comment", "Expires:    As per key policy"),
                ("Comment", "Type:    Post-Quantum Hybrid (secret key available)"),
                ("Comment", "Usage:    Signing, Encryption, Certifying User-IDs"),
                ("Comment", format!("Fingerprint:    {}", fp_formatted).as_str()),
            ]
        )?;

        cert.as_tsk().serialize(&mut writer)?;
        writer.finalize()?;
    }

    // Save public key with detailed headers
    let public_filename = format!("{}_public.asc", name.replace(" ", "_"));
    let mut public_file = File::create(&public_filename)?;

    {
        let mut writer = Writer::with_headers(
            &mut public_file,
            Kind::PublicKey,
            vec![
                ("Comment", format!("User-ID:    {}", name).as_str()),
                ("Comment", format!("a.k.a.:    {}", email).as_str()),
                ("Comment", format!("Created:    {:?}", created).as_str()),
                ("Comment", "Expires:    As per key policy"),
                ("Comment", "Type:    Post-Quantum Hybrid (public key)"),
                ("Comment", "Algorithms:    SLHDSA256s (signing), MLKEM1024_X448 (encryption)"),
                ("Comment", format!("Fingerprint:    {}", fp_formatted).as_str()),
            ]
        )?;

        cert.serialize(&mut writer)?;
        writer.finalize()?;
    }

    println!("✅ Keys saved:");
    println!("  Secret key: {}", secret_filename);
    println!("  Public key: {}", public_filename);

    // Display key structure
    println!("\n📋 Key Structure:");
    println!("  Primary key: {} (certification + signing)", cert.primary_key().key().pk_algo());
    for (i, ka) in cert.keys().subkeys().enumerate() {
        println!("  Subkey {}: {}", i + 1, ka.key().pk_algo());
    }

    Ok(())
}
