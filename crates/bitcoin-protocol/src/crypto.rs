//! secp256k1 ECDSA and BIP340 Schnorr primitives.

use secp256k1::{
    ecdsa::Signature as EcdsaSignature, schnorr::Signature as SchnorrSignature,
    Keypair, Message, PublicKey, Secp256k1, SecretKey, XOnlyPublicKey,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CryptoError {
    #[error("invalid secret key")]
    InvalidSecretKey,
    #[error("invalid message digest")]
    InvalidMessage,
    #[error("invalid DER ECDSA signature")]
    InvalidEcdsaSignature,
    #[error("invalid Schnorr signature")]
    InvalidSchnorrSignature,
    #[error("signature verification failed")]
    VerificationFailed,
}

pub fn secret_key(bytes: [u8; 32]) -> Result<SecretKey, CryptoError> {
    SecretKey::from_slice(&bytes).map_err(|_| CryptoError::InvalidSecretKey)
}

pub fn compressed_public_key(secret: &SecretKey) -> PublicKey {
    PublicKey::from_secret_key(&Secp256k1::new(), secret)
}

pub fn ecdsa_sign_der(digest: [u8; 32], secret: &SecretKey) -> Vec<u8> {
    let message = Message::from_digest_slice(&digest)
        .expect("a fixed-size 32-byte digest is a valid secp256k1 message");
    Secp256k1::new()
        .sign_ecdsa(&message, secret)
        .serialize_der()
        .to_vec()
}

pub fn ecdsa_verify_der(
    digest: [u8; 32],
    signature_der: &[u8],
    public_key: &PublicKey,
) -> Result<(), CryptoError> {
    let message = Message::from_digest_slice(&digest).map_err(|_| CryptoError::InvalidMessage)?;
    let signature = EcdsaSignature::from_der(signature_der)
        .map_err(|_| CryptoError::InvalidEcdsaSignature)?;
    Secp256k1::verification_only()
        .verify_ecdsa(&message, &signature, public_key)
        .map_err(|_| CryptoError::VerificationFailed)
}

pub fn schnorr_sign_bip340(digest: [u8; 32], secret: &SecretKey) -> [u8; 64] {
    let message = Message::from_digest_slice(&digest)
        .expect("a fixed-size 32-byte digest is a valid secp256k1 message");
    let secp = Secp256k1::new();
    let keypair = Keypair::from_secret_key(&secp, secret);
    secp.sign_schnorr_no_aux_rand(&message, &keypair).serialize()
}

pub fn schnorr_verify_bip340(
    digest: [u8; 32],
    signature: &[u8; 64],
    public_key: &XOnlyPublicKey,
) -> Result<(), CryptoError> {
    let message = Message::from_digest_slice(&digest).map_err(|_| CryptoError::InvalidMessage)?;
    let signature = SchnorrSignature::from_slice(signature)
        .map_err(|_| CryptoError::InvalidSchnorrSignature)?;
    Secp256k1::verification_only()
        .verify_schnorr(&signature, &message, public_key)
        .map_err(|_| CryptoError::VerificationFailed)
}

pub fn x_only_public_key(secret: &SecretKey) -> XOnlyPublicKey {
    let secp = Secp256k1::new();
    let keypair = Keypair::from_secret_key(&secp, secret);
    keypair.x_only_public_key().0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ecdsa_der_round_trip_and_tamper_rejection() {
        let key = secret_key([1; 32]).unwrap();
        let digest = [42; 32];
        let public = compressed_public_key(&key);
        let signature = ecdsa_sign_der(digest, &key);
        assert!(ecdsa_verify_der(digest, &signature, &public).is_ok());
        assert!(ecdsa_verify_der([43; 32], &signature, &public).is_err());
    }

    #[test]
    fn bip340_schnorr_round_trip_and_tamper_rejection() {
        let key = secret_key([2; 32]).unwrap();
        let digest = [7; 32];
        let public = x_only_public_key(&key);
        let signature = schnorr_sign_bip340(digest, &key);
        assert!(schnorr_verify_bip340(digest, &signature, &public).is_ok());
        assert!(schnorr_verify_bip340([8; 32], &signature, &public).is_err());
    }

    #[test]
    fn invalid_zero_secret_is_rejected() {
        assert!(secret_key([0; 32]).is_err());
    }
}
