use secp256k1::Message;
use secp256k1::ecdsa::{Signature, RecoveryId};

use tiny_keccak::Hasher::Keccak::v256;
use hex;


pub fn verify_signature(signature: &str, message: &str) -> Result<String, String> {
    // Step 1: Convert the signature and message to the required types
    let signature_bytes = hex::decode(signature).map_err(|_| "Invalid signature hex")?;
    let message_bytes = hex::decode(message).map_err(|_| "Invalid message hex")?;
    
    // Ethereum prefixed message (to avoid signing raw data)
    let eth_prefix = format!("\x19Ethereum Signed Message:\n{}", message_bytes.len());
    // let mut keccak = Keccak::v256();
    keccak.update(eth_prefix.as_bytes());
    keccak.update(&message_bytes);
    
    let mut output = [0u8; 32];
    keccak.finalize(&mut output);
    
    // Step 2: Create the secp256k1 message
    let msg = Message::parse(&output);

    // Step 3: Recover the public key from the signature and recovery ID
    if signature_bytes.len() != 65 {
        return Err("Invalid signature length".to_string());
    }
    
    let recovery_id = RecoveryId::parse(signature_bytes[64]).map_err(|_| "Invalid recovery ID")?;
    let sig = Signature::parse_slice(&signature_bytes[0..64]).map_err(|_| "Invalid signature")?;

    let pub_key = recover(&msg, &sig, &recovery_id).map_err(|_| "Failed to recover public key")?;

    // Step 4: Hash the public key to get the address (Keccak-256)
    let pub_key_bytes = pub_key.serialize()[1..].to_vec();  // Strip the leading byte
    let mut keccak = Keccak::v256();
    keccak.update(&pub_key_bytes);
    
    let mut address_bytes = [0u8; 32];
    keccak.finalize(&mut address_bytes);
    
    // The address is the last 20 bytes of the Keccak hash of the public key
    let address = &address_bytes[12..];
    
    // Step 5: Convert the address to a hex string
    Ok(format!("0x{}", hex::encode(address)))
}