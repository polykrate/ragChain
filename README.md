<p align="center">
  <img src="media/tanssi.png" width="360">
</p>

# RAG Chain - Decentralized Workflow & Signature Infrastructure

**A Substrate-based blockchain for cryptographic signatures, RAG workflows, and decentralized PKI**

Built on [Tanssi](https://www.tanssi.network) appchain infrastructure for permissionless deployment.

## 🎯 Features

### 🔐 Crypto-Trail Pallet
Electronic signatures with cryptographic proof storage:
- **Store encrypted signatures** with ChaCha20-Poly1305
- **Ephemeral key exchange** for secure data transmission
- **TTL management** with automatic cleanup (120-360 days)
- **Stake-based anti-spam** (0.15 RAG per signature)
- **Anyone can extend** trails by adding stake

### 📋 RAG Pallet
Retrieval-Augmented Generation workflows on-chain:
- **Store workflow metadata** (instructions, resources, schemas)
- **Tag-based search** for efficient retrieval
- **Multi-step workflows** with cryptographic trails
- **Configurable TTL** (180-360 days)
- **Stake-based storage** (3.0 RAG per workflow)

### 🔑 PKI Pallet
Decentralized Public Key Infrastructure:
- **Store public keys and multiaddrs** for IPFS/Libp2p
- **Profile management** with configurable TTL
- **Peer discovery** for decentralized networks

## 🚀 Quick Start

### Prerequisites

- Rust toolchain (stable)
- Substrate development environment
- Node.js & pnpm (for tests)

See [Substrate's Getting Started Guide](https://substrate.dev/docs/en/knowledgebase/getting-started/) for environment setup.

### Build

```bash
# Clone the repository
git clone https://github.com/your-org/rag-chain
cd rag-chain

# Build the node (first build takes ~30min)
cargo build --release
```

### Run Local Development Node

```bash
# Run in development mode with instant seal
./target/release/container-chain-template-simple-node --dev

# Or with 6-second block time
./target/release/container-chain-template-simple-node --dev --sealing 6000
```

## 🧪 Testing

### Rust Unit Tests

```bash
# Run all pallet tests
cargo test --release

# Test specific pallet
cargo test --package pallet-crypto-trail --release
cargo test --package pallet-rag --release
cargo test --package pallet-pki --release
```

### Typescript Integration Tests

```bash
# Install dependencies
nvm use
pnpm install

# Create local interfaces
cd typescript-api && pnpm create-local-interfaces && cd ..

# Run tests
cd test
pnpm moonwall test dev_tanssi
```

## 📊 Benchmarking

Benchmarks are generated using `frame-omni-bencher`:

```bash
# Build runtime with benchmarks enabled
cargo build --release --features runtime-benchmarks

# Run benchmarks for Crypto-Trail
frame-omni-bencher v1 benchmark pallet \
  --runtime target/release/wbuild/container-chain-template-simple-runtime/container_chain_template_simple_runtime.compact.compressed.wasm \
  --pallet pallet_crypto_trail \
  --extrinsic "*" \
  --steps 20 \
  --repeat 10 \
  --output pallets/crypto-trail/src/weights.rs

# Run benchmarks for RAG
frame-omni-bencher v1 benchmark pallet \
  --runtime target/release/wbuild/container-chain-template-simple-runtime/container_chain_template_simple_runtime.compact.compressed.wasm \
  --pallet pallet_rag \
  --extrinsic "*" \
  --steps 20 \
  --repeat 10 \
  --output pallets/rag/src/weights.rs
```

## 📈 Performance

Real benchmarks on standard hardware:

| Pallet | Extrinsic | Time | Reads | Writes |
|--------|-----------|------|-------|--------|
| **Crypto-Trail** | store_trail | 55.93µs | 2 | 2 |
| | extend_trail | 70.00µs | 3 | 3 |
| | ping_trail | 25.34µs | 1 | 0 |
| **RAG** | store_metadata | 61.74µs | 2 | 2 |
| | extend_metadata | 67.12µs | 3 | 3 |
| | remove_metadata | 62.16µs | 2 | 2 |
| | slash_metadata | 83.02µs | 3 | 3 |

## ⚙️ Configuration

### Runtime Parameters

**Crypto-Trail:**
- Minimum Stake: `0.15 RAG` (150 MILLIUNIT)
- Default TTL: `120 days` (518,400 blocks)
- Extension Period: `120 days` (518,400 blocks)
- Max Extensions: **Unlimited** (extendable indefinitely)

**RAG Workflows:**
- Minimum Stake: `3.0 RAG` (3 UNIT)
- Default TTL: `180 days` (777,600 blocks)
- Extension Period: `180 days` (777,600 blocks)
- Max Extensions: **Unlimited** (extendable indefinitely)

**PKI:**
- Minimum Stake: `0.01 RAG` (10 MILLIUNIT)
- Default TTL: `30 days` (129,600 blocks)
- Extension Period: `30 days` (129,600 blocks)

### Anti-Bloat Strategy

1. **Stake-based storage**: Required deposit for all data
2. **TTL with automatic cleanup**: Expired data is removed
3. **Extension requires additional stake**: 100% of initial stake
4. **Economic ratios aligned with Substrate standards**:
   - Crypto-Trail: 0.00125 RAG/day
   - RAG Workflows: 0.0167 RAG/day

## 🏗️ Architecture

```
RAG Chain
├── pallets/
│   ├── crypto-trail/     # Electronic signatures
│   ├── rag/              # RAG workflows
│   ├── pki/              # Public Key Infrastructure
│   └── ...               # Other Tanssi pallets
├── runtime/
│   └── container-chains/runtime-templates/simple/
└── node/
    └── container-chains/nodes/simple/
```

## 💰 Economics

### Stake Model

All stakes are **fully refundable** upon expiration or manual removal.

**Cost Breakdown (1 RAG = 0.50€ estimated):**

| Operation | Stake | Duration | Cost/Day | Real Cost |
|-----------|-------|----------|----------|-----------|
| Store signature | 0.15 RAG | 120d | 0.00125 RAG | ~0€ (gas only) |
| Store workflow | 3.0 RAG | 180d | 0.0167 RAG | ~0€ (gas only) |
| Extend signature | +0.15 RAG | +120d | 0.00125 RAG | ~0€ (gas only) |
| Extend workflow | +3.0 RAG | +180d | 0.0167 RAG | ~0€ (gas only) |

**Real cost = Gas only (~0.0001 RAG ≈ 0.00005€ per transaction)**

### Third-Party Extensions

Anyone can extend a trail/workflow by staking the required amount. Upon expiration, **all stake returns to the original creator**, not the extender. This allows:
- Services to maintain important records
- DAOs to preserve community workflows
- Partners to keep shared signatures alive

## 🔒 Security

See [SECURITY.md](SECURITY.md) for security policy and vulnerability reporting.

## 📄 License

GPL v3 - See [LICENSE](LICENSE)

Custom pallets (crypto-trail, rag, pki) are licensed under:
- SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

## 🤝 Contributing

Contributions are welcome! Please ensure:
1. All tests pass: `cargo test --release`
2. Code is formatted: `cargo fmt`
3. No clippy warnings: `cargo clippy --release -- -D warnings`
4. Benchmarks updated if extrinsics modified

## 📚 Documentation

- [Benchmarking Guide](docs/benchmarking.md)
- [Clippy Guide](docs/clippy.md)
- [Technical Docs](docs/README.md)

## 🌐 Links

- **Tanssi Network**: [tanssi.network](https://www.tanssi.network)
- **Substrate**: [substrate.io](https://substrate.io)
- **Polkadot**: [polkadot.network](https://polkadot.network)

---

Built with ❤️ on Substrate
