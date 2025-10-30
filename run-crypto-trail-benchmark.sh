#!/usr/bin/env bash

# Script pour générer les weights du pallet crypto-trail avec frame-omni-bencher

set -e

cd "$(dirname "$0")"

echo "========================================="
echo "Génération des weights pour pallet_crypto_trail"
echo "========================================="

# Vérifier que le WASM existe
WASM_PATH="target/release/wbuild/container-chain-template-simple-runtime/container_chain_template_simple_runtime.compact.compressed.wasm"

if [ ! -f "$WASM_PATH" ]; then
    echo "❌ Erreur: WASM introuvable à $WASM_PATH"
    echo "Veuillez d'abord compiler avec:"
    echo "CC=gcc-14 CXX=g++-14 cargo build --release --features=runtime-benchmarks -p container-chain-template-simple-runtime"
    exit 1
fi

echo "✅ WASM trouvé: $WASM_PATH"
echo ""

# Lancer frame-omni-bencher
echo "🚀 Lancement des benchmarks..."
/home/polycrate/projets/non_a/human-context-protocol/frame-omni-bencher v1 benchmark pallet \
  --runtime "$WASM_PATH" \
  --pallet pallet_crypto_trail \
  --extrinsic '*' \
  --steps 20 \
  --repeat 10 \
  --output pallets/crypto-trail/src/weights.rs \
  --template benchmarking/frame-weight-pallet-template.hbs \
  --genesis-builder=none

echo ""
echo "✅ Weights générés avec succès dans pallets/crypto-trail/src/weights.rs"
echo ""
echo "Vérification du fichier généré..."
ls -lh pallets/crypto-trail/src/weights.rs

