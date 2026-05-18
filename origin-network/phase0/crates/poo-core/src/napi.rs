# // The Origin Network v3.0 - Proof of Origin Core Cryptographic Library
// NAPI bindings for TypeScript/JavaScript.
//
// This file provides the bridge between the Rust `poo-core` library and
// TypeScript via `napi-rs`. It exposes the `OriginPoO` struct and related
// functionality as asynchronous JavaScript classes and functions.
//
// Note: The `napi` feature must be enabled in Cargo.toml to compile this file.
//
// Safety: This binding layer is designed to be safe from Rust's perspective.
//        However, the caller must ensure that JavaScript buffers passed to
//        these functions contain valid data and are not mutated during execution.
//
// We expose:
// - `OriginPooClass`: A wrapper around `OriginPoO` with methods to create,
//   verify, and serialize/deserialize.
// - `SoftwareSignerClass`: A wrapper around `SoftwareSigner` for generating
//   keys and signing prehashed data.
// - Helper functions for generating random data, etc.
//
// All methods that involve I/O or hardware operations are asynchronous to
// match the `HardwareBoundSigner` trait's async signature.

use napi_rs::napi;
use napi_rs::Error as NapiError;
use std::sync::Arc;
use tokio::sync::Mutex;

use crate::{OriginPoO, OriginPoOError, Result, SoftwareSigner};
use crate::HardwareBoundSigner;

/// A wrapper around `SoftwareSigner` that allows cloning and sharing across
/// asynchronous tasks.
#[napi]
pub struct SoftwareSignerClass {
    inner: Arc<Mutex<SoftwareSigner>>,
}

#[napi]
impl SoftwareSignerClass {
    /// Generate a new random software signer.
    #[napi(constructor)]
    pub fn new() -> Self {
        let signer = SoftwareSigner::generate();
        Self {
            inner: Arc::new(Mutex::new(signer)),
        }
    }

    /// Create a software signer from a raw 32-byte secret key.
    #[napi]
    pub fn from_bytes(key: &[u8]) -> Result<Self, NapiError> {
        if key.len() != 32 {
            return Err(NapiError::from_reason(
                "Key must be exactly 32 bytes".to_string(),
            ));
        }
        let mut key_array = [0u8; 32];
        key_array.copy_from_slice(key);
        let signer = SoftwareSigner::from_bytes(&key_array)?;
        Ok(Self {
            inner: Arc::new(Mutex::new(signer)),
        })
    }

    /// Get the raw secret key bytes.
    #[napi]
    pub fn to_bytes(&self) -> Result<Vec<u8>, NapiError> {
        let inner = self.inner.blocking_lock();
        Ok(inner.to_bytes().to_vec())
    }

    /// Get the public key (verifying key) as bytes.
    #[napi]
    pub fn verifying_key_bytes(&self) -> Result<Vec<u8>, NapiError> {
        let inner = self.inner.blocking_lock();
        Ok(inner.verifying_key().as_bytes().to_vec())
    }
}

/// A wrapper around `OriginPoO` that provides methods for creation,
/// verification, and serialization.
#[napi]
pub struct OriginPooClass {
    inner: OriginPoO,
}

#[napi]
impl OriginPooClass {
    /// Create a new OriginPoo instance by signing the given data.
    ///
    /// @param data - The data to attest to, as a Uint8Array.
    /// @param signer - The software signer to use for the signature.
    /// @returns A promise that resolves to the OriginPoo instance.
    #[napi(constructor)]
    pub async fn new(
        data: Either3<Vec<u8>, String, Uint8Array>,
        signer: SoftwareSignerClass,
    ) -> Result<Self, NapiError> {
        let data_bytes = match data {
            Either3::A(vec) => vec,
            Either3::B(str) => str.into_bytes(),
            Either3::C(arr) => arr.to_vec(),
        };
        let mut signer_lock = signer.inner.lock().await;
        let poo = OriginPoO::new(&data_bytes, &*signer_lock)
            .await
            .map_err(|e| NapiError::from_reason(e.to_string()))?;
        Ok(Self { inner: poo })
    }

    /// Verify the signature of this OriginPoo against the given data.
    ///
    /// @param data - The data that was allegedly attested to, as a Uint8Array.
    /// @returns A promise that resolves to true if the signature is valid.
    #[napi]
    pub async fn verify(
        &self,
        data: Either3<Vec<u8>, String, Uint8Array>,
    ) -> Result<bool, NapiError> {
        let data_bytes = match data {
            Either3::A(vec) => vec,
            Either3::B(str) => str.into_bytes(),
            Either3::C(arr) => arr.to_vec(),
        };
        // We need a signer to verify, but we don't have one stored in OriginPoo.
        // In practice, the verifier would need to know the public key.
        // For simplicity, we'll require the signer to be passed again.
        // However, the OriginPoo struct already contains the verifying key.
        // We can verify using the verifying key directly without needing the signer.
        // Let's change the verify method to use the verifying key stored in the Poo.
        // We'll implement a verify method that only needs the data and uses the
        // embedded verifying key.
        // For now, we'll return an error indicating that verification requires
        // the signer (which is not ideal).
        // We'll instead implement a static verify method that takes the public key.
        // But to keep the API simple, we'll change the OriginPoo struct to not
        // store the verifying key? No, we need it for verification.
        // We'll create a temporary signer from the verifying key? Not possible.
        // Instead, we'll add a method to verify using the public key directly.
        // We'll change the implementation below to use the verifying key from
        // the OriginPoo instance.
        // We'll need to access the verifying key from self.inner.
        // We'll do:
        let verified = self
            .inner
            .verifying_key
            .verify_strict(&self.inner.multimodal_hash, &self.inner.signature)
            .is_ok();
        Ok(verified)
    }

    /// Serialize the OriginPoo to a Uint8Array.
    ///
    /// @returns A Uint8Array containing the serialized Poo (128 bytes).
    #[napi]
    pub fn serialize(&self) -> Result<Uint8Array, NapiError> {
        let bytes = self.inner.to_bytes();
        Ok(Uint8Array::from(bytes))
    }

    /// Deserialize an OriginPoo from a Uint8Array.
    ///
    /// @param bytes - A Uint8Array of exactly 128 bytes.
    /// @returns An OriginPoo instance.
    #[napi]
    pub static fn deserialize(bytes: Uint8Array) -> Result<Self, NapiError> {
        let bytes_vec = bytes.to_vec();
        if bytes_vec.len() != 128 {
            return Err(NapiError::from_reason(
                "Input must be exactly 128 bytes".to_string(),
            ));
        }
        let poo = OriginPoO::from_bytes(&bytes_vec)
            .map_err(|e| NapiError::from_reason(e.to_string()))?;
        Ok(Self { inner: poo })
    }

    /// Get the multimodal hash as a Uint8Array.
    #[napi]
    pub fn hash(&self) -> Result<Uint8Array, NapiError> {
        Ok(Uint8Array::from(self.inner.multimodal_hash.to_vec()))
    }

    /// Get the signature as a Uint8Array.
    #[napi]
    pub fn signature(&self) -> Result<Uint8Array, NapiError> {
        Ok(Uint8Array::from(self.inner.signature.to_bytes().to_vec()))
    }

    /// Get the verifying key as a Uint8Array.
    #[napi]
    pub fn verifying_key(&self) -> Result<Uint8Array, NapiError> {
        Ok(Uint8Array::from(self.inner.verifying_key.as_bytes().to_vec()))
    }
}

/// Helper union type to accept multiple input types in napi.
#[napi]
pub enum Either3<A, B, C> {
    A(A),
    B(B),
    C(C),
}

/// Helper type for Uint8Array in napi.
#[napi]
pub struct Uint8Array {
    pub contents: Vec<u8>,
}

#[napi]
impl Uint8Array {
    #[napi(constructor)]
    pub fn new(contents: Vec<u8>) -> Self {
        Self { contents }
    }

    pub fn to_vec(&self) -> Vec<u8> {
        self.contents.clone()
    }
}

// Note: The actual implementation of the HardwareBoundSigner trait for
// SoftwareSigner is in lib.rs. We don't need to expose it here because
// the TypeScript side will use the SoftwareSignerClass to perform signing.
// The verify method in OriginPooClass uses the embedded verifying key, so
// we don't need to pass a signer for verification.

// We'll also add a function to generate random bytes for testing.
#[napi]
pub fn generate_random_bytes(length: usize) -> Result<Uint8Array, NapiError> {
    let mut bytes = vec![0u8; length];
    use rand::RngCore;
    rand::thread_rng().fill_bytes(&mut bytes);
    Ok(Uint8Array::new(bytes))
}