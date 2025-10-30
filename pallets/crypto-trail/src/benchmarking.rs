// Copyright (C) 2025 Tanssi
// SPDX-License-Identifier: GPL-3.0-or-later WITH Classpath-exception-2.0

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use super::*;
use frame_benchmarking::v2::*;
use frame_support::traits::{Currency, Get};

#[allow(unused)]
use crate::Pallet as CryptoTrail;

#[benchmarks]
mod benchmarks {
	use super::*;
	use frame_system::RawOrigin;

	#[benchmark]
	fn store_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Give the caller enough balance to pay for the stake
		let min_stake = T::MinimumStake::get();
		T::Currency::make_free_balance_be(&caller, min_stake * 1000u32.into());

		// Prepare test data with fixed sizes
		// Note: Signature verification is skipped in benchmarks (feature = "runtime-benchmarks")
		// Cryptographic operations are benchmarked separately in sp-core
		let content_hash = [1u8; 32];       // Hash32 for content
		let encrypted_cid = [2u8; 52];      // ChaCha20-Poly1305 encrypted CID (36 + 16 tag)
		let ephemeral_pubkey = [3u8; 32];   // Ephemeral public key
		let cid_nonce = [4u8; 12];          // Nonce for CID encryption
		let content_nonce = [5u8; 12];      // Nonce for content encryption
		let substrate_signature = [6u8; 64]; // Sr25519 signature (not verified in benchmarks)

		#[extrinsic_call]
		store_trail(
			RawOrigin::Signed(caller.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature,
		);

		// Verify the trail was stored
		assert!(CryptoTrails::<T>::contains_key(&content_hash));
		let stored = CryptoTrails::<T>::get(&content_hash).unwrap();
		assert_eq!(stored.creator, caller);
	}

	#[benchmark]
	fn extend_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Give the caller enough balance to pay for the stake
		let min_stake = T::MinimumStake::get();
		T::Currency::make_free_balance_be(&caller, min_stake * 1000u32.into());
		
		// Prepare test data with fixed sizes
		let content_hash = [1u8; 32];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		let substrate_signature = [6u8; 64];

		// Setup: Store trail first to have something to extend
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		);

		// Get initial expiration time for verification
		let initial_expires_at = CryptoTrails::<T>::get(&content_hash).unwrap().expires_at;

		#[extrinsic_call]
		extend_trail(RawOrigin::Signed(caller), content_hash);

		// Verify trail still exists and has been extended
		assert!(CryptoTrails::<T>::contains_key(&content_hash));
		let extended = CryptoTrails::<T>::get(&content_hash).unwrap();
		assert!(extended.expires_at > initial_expires_at);
	}

	#[benchmark]
	fn ping_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Give the caller enough balance to pay for the stake
		let min_stake = T::MinimumStake::get();
		T::Currency::make_free_balance_be(&caller, min_stake * 1000u32.into());
		
		// Prepare test data with fixed sizes
		let content_hash = [1u8; 32];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		let substrate_signature = [6u8; 64];

		// Setup: Store trail first to have something to ping
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		);

		#[extrinsic_call]
		ping_trail(RawOrigin::Signed(caller), content_hash);

		// Verify trail still exists (ping doesn't modify storage)
		assert!(CryptoTrails::<T>::contains_key(&content_hash));
	}

	impl_benchmark_test_suite!(CryptoTrail, crate::mock::new_test_ext(), crate::mock::Test);
} 