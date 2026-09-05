// WASM bindings for the OpenVM v2 STARK verifier
use openvm_stark_sdk::openvm_stark_backend::codec::Decode;
use openvm_verify_stark_host::{
    verify_vm_stark_proof_decoded, vk::VmStarkVerifyingKey, VmStarkProof,
};
use wasm_bindgen::prelude::*;

const ZSTD_FRAME_MAGIC: [u8; 4] = [0x28, 0xB5, 0x2F, 0xFD];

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
///   `VmStarkProof` encoded with the stark-backend codec)
/// * `vk_bytes` - The serialized verification key (bincode 1.x or bitcode)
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

    let vk = decode_vk(vk_bytes)?;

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

/// Decode a cached VM verifying key, accepting either encoding it may carry.
///
/// Mirrors `load_vm_vk` in openvm-eth's `bin/reth-verify`. axiom-edge's
/// `generate_edge_vm_vk` writes **bincode 1.x**, which is the format of every VK
/// generated since that switch. openvm's own `vk::write_vk_to_file` writes
/// **bitcode**, which is what older checked-in VKs are. Neither encoding is
/// self-describing, so try both rather than force a flag day - a VK that predates
/// the bincode switch still verifies.
fn decode_vk(vk_bytes: &[u8]) -> Result<VmStarkVerifyingKey, JsValue> {
    let bincode_err = match bincode1::deserialize::<VmStarkVerifyingKey>(vk_bytes) {
        Ok(vk) => {
            console_log!("Decoded verification key as bincode 1.x");
            return Ok(vk);
        }
        Err(e) => e,
    };

    let bitcode_err = match bitcode::deserialize::<VmStarkVerifyingKey>(vk_bytes) {
        Ok(vk) => {
            console_log!("Decoded verification key as bitcode");
            return Ok(vk);
        }
        Err(e) => e,
    };

    Err(JsValue::from_str(&format!(
        "Failed to decode verification key as either encoding. \
         bincode (axiom-edge generate_edge_vm_vk): {}; \
         bitcode (openvm write_vk_to_file): {}",
        bincode_err, bitcode_err
    )))
}

fn decode_final_proof(proof_bytes: &[u8]) -> Result<VmStarkProof, JsValue> {
    let decoded = if proof_bytes.starts_with(&ZSTD_FRAME_MAGIC) {
        zstd::decode_all(proof_bytes)
            .map_err(|e| JsValue::from_str(&format!("Failed to zstd-decompress proof: {}", e)))?
    } else {
        proof_bytes.to_vec()
    };

    VmStarkProof::decode_from_bytes(&decoded)
        .map_err(|e| JsValue::from_str(&format!("Failed to decode STARK proof: {}", e)))
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = console)]
    fn log(s: &str);
}

fn log_to_console(message: &str) {
    log(message);
}
