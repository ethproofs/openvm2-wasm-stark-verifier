// WASM bindings for the OpenVM v2 STARK verifier
use openvm_circuit::system::memory::{merkle::public_values::UserPublicValuesProof, CHUNK};
use openvm_stark_sdk::{
    config::baby_bear_poseidon2::{BabyBearPoseidon2Config as SC, F},
    openvm_stark_backend::proof::Proof,
};
use openvm_verify_stark_host::{
    verify_vm_stark_proof_decoded, vk::VmStarkVerifyingKey, VmStarkProof,
};
use wasm_bindgen::prelude::*;

const ZSTD_FRAME_MAGIC: [u8; 4] = [0x28, 0xB5, 0x2F, 0xFD];

// Persisted final-proof wrapper produced by openvm-eth/reth-verify.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct StarkProofWithPublicValue<Field> {
    proof: Proof<SC>,
    user_public_values: Option<UserPublicValuesProof<CHUNK, Field>>,
}

#[allow(unused_macros)]
macro_rules! console_log {
    ($($t:tt)*) => (log_to_console(&format!($($t)*)))
}

#[wasm_bindgen(start)]
pub fn main() {
    console_error_panic_hook::set_once();
}

/// Verify an OpenVM v2 STARK proof
///
/// # Arguments
/// * `proof_bytes` - Persisted STARK final proof (optionally zstd-compressed,
///   bincode1-encoded `StarkProofWithPublicValue<F>`)
/// * `vk_bytes` - The serialized verification key (bitcode format)
///
/// # Returns
/// * `Result<bool, JsValue>` - Ok(true) if proof is valid, Ok(false) if invalid, Err for errors
#[wasm_bindgen]
pub fn verify_stark(proof_bytes: &[u8], vk_bytes: &[u8]) -> Result<bool, JsValue> {
    console_log!(
        "verify_stark called with proof_bytes.len()={}, vk_bytes.len()={}",
        proof_bytes.len(),
        vk_bytes.len()
    );

    let vk: VmStarkVerifyingKey = bitcode::deserialize(vk_bytes).map_err(|e| {
        JsValue::from_str(&format!("Failed to deserialize verification key: {}", e))
    })?;

    let proof = decode_final_proof(proof_bytes)?;

    match verify_vm_stark_proof_decoded(&vk, &proof) {
        Ok(()) => {
            console_log!("OpenVM v2 verification succeeded");
            Ok(true)
        }
        Err(e) => {
            console_log!("OpenVM v2 verification failed: {}", e);
            Ok(false)
        }
    }
}

fn decode_final_proof(proof_bytes: &[u8]) -> Result<VmStarkProof, JsValue> {
    let decoded = if proof_bytes.starts_with(&ZSTD_FRAME_MAGIC) {
        zstd::decode_all(proof_bytes)
            .map_err(|e| JsValue::from_str(&format!("Failed to zstd-decompress proof: {}", e)))?
    } else {
        proof_bytes.to_vec()
    };

    let proof: StarkProofWithPublicValue<F> = bincode1::deserialize(&decoded)
        .map_err(|e| JsValue::from_str(&format!("Failed to deserialize STARK proof: {}", e)))?;

    let user_pvs_proof = proof.user_public_values.ok_or_else(|| {
        JsValue::from_str("Proof does not include user public values; not a final STARK proof")
    })?;

    Ok(VmStarkProof {
        inner: proof.proof,
        user_pvs_proof,
        deferral_merkle_proofs: None,
    })
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

fn log_to_console(message: &str) {
    log(message);
}
