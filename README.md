# OpenVM v2 Wasm Stark Verifier

WebAssembly bindings for the OpenVM v2 STARK verifier.

## Overview

This module builds the `verify_vm_stark_proof_decoded` function from the OpenVM v2 `openvm-verify-stark-host` library into WebAssembly, enabling STARK proof verification to run directly in both web browsers and Node.js environments.

This is the v2 counterpart of [openvm-wasm-stark-verifier](https://github.com/ethproofs/openvm-wasm-stark-verifier), updated to work with the OpenVM v2 proof format from [openvm-eth/bin/reth-verify](https://github.com/axiom-crypto/openvm-eth/tree/main/bin/reth-verify).

## Usage

### Installation

```bash
npm install @ethproofs/openvm2-wasm-stark-verifier
```

### React Integration

```typescript
import init, {
  main,
  verify_stark,
} from '@ethproofs/openvm2-wasm-stark-verifier';

await init(); // Initialize WASM (if needed)
main(); // Initialize panic hook

// Verify a proof (supports both raw and zstd-compressed proofs)
const isValid = verify_stark(proofBytes, vkBytes);
```

### Node.js Usage

```javascript
const { main, verify_stark } = require('@ethproofs/openvm2-wasm-stark-verifier');

// The Node.js version initializes automatically

main(); // Initialize panic hook
const result = verify_stark(proofBytes, vkBytes);
```

## Proof Format

- **Proof bytes**: A `VmStarkProof` encoded with the OpenVM stark-backend codec (`VmStarkProof::decode_from_bytes`), optionally zstd-compressed
- **VK bytes**: Serialized `VmStarkVerifyingKey` in bitcode format

This matches the proof format produced by the [openvm-eth reth-benchmark](https://github.com/axiom-crypto/openvm-eth) tooling.

## Testing

### Installation

```bash
npm install
```

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [wasm-pack](https://rustwasm.github.io/wasm-pack/installer/)

### Building

```bash
# Build for all targets
npm run build:all
```

### Node.js Example

```bash
npm run test:node
```

This runs the Node.js example that loads proof and verification key files from the filesystem and verifies them.

### Browser Example

```bash
npm run test
```

This starts a local HTTP server at `http://localhost:8080` with a browser example that demonstrates:

- Loading the WASM module in a browser environment
- File upload interface for proof and verification key files
- Interactive STARK proof verification
- Performance metrics and detailed logging
- Error handling and user feedback

**Note:** The browser example requires files to be served over HTTP due to WASM CORS restrictions. The included server script handles this automatically.
