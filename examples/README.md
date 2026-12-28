# Examples — Deterministic Signing Episodes

This directory contains examples demonstrating the currently
implemented capabilities of Deterministic Signing Episodes.

Examples must distinguish implemented Phase I functionality
from planned cryptographic capabilities.

---

## Available Examples

### eth_integration.rs

**Status:** Phase I demonstration

This example demonstrates:

- deterministic episode execution
- deterministic placeholder output
- audit record consistency
- repeated execution comparison
- cleanup routine completion reporting

The example uses the existing `Episode::execute()` API.

It does not implement Ethereum transaction signing.

---

## Running the Example

### From the repository root:

```bash
cargo run --example eth_integration
```

The example executes two equivalent episodes and compares their deterministic outputs.

---

## Current Limitations

### The Phase I demonstration does not provide:

- real Ethereum transaction signing
- cryptographic signature generation
- threshold signing
- real Shamir Secret Sharing reconstruction
- cryptographic replay verification
- production-ready key management

The output named signature is a deterministic placeholder, not a cryptographic signature.

The zeroized audit field indicates that the cleanup routine completed during successful episode execution.

It does not prove that every copy of sensitive material has been removed from process memory.

---

## Security Notice

Use synthetic demonstration data only.

Do not provide real private keys, wallet recovery phrases, production secret shares, or other sensitive cryptographic material.

---

## Future Development

### Future phases may introduce:

- Ethereum transaction serialization
- cryptographic signing and verification
- threshold authorization workflows
- real Shamir Secret Sharing
- cryptographic replay verification
- extended audit records

These capabilities are not implemented by the current example.

---

## Licensing

The examples follow the repository's MIT license.
