use super::*;
use frame::{deps::frame_benchmarking::v2::*, prelude::*};

#[allow(unused)]
use crate::Pallet as CryptoTrail;

#[benchmarks]
mod benchmarks {
	use super::*;
	use frame_system::RawOrigin;

	#[benchmark]
	fn store_trail() {
		let caller: T::AccountId = whitelisted_caller();

		// Prepare test data with fixed sizes
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		#[extrinsic_call]
		store_trail(
			RawOrigin::Signed(caller),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature,
		);

		// Verify the trail was stored
		assert!(CryptoTrails::<T>::contains_key(&coordination_hash));
	}

	#[benchmark]
	fn extend_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Prepare test data with fixed sizes
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Setup: store trail first
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		);

		#[extrinsic_call]
		extend_trail(RawOrigin::Signed(caller.clone()), coordination_hash);

		// Verify trail still exists and has been extended
		assert!(CryptoTrails::<T>::contains_key(&coordination_hash));
	}

	#[benchmark]
	fn ping_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Prepare test data with fixed sizes
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Setup: store trail first
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		);

		#[extrinsic_call]
		ping_trail(RawOrigin::Signed(caller.clone()), coordination_hash);

		// Verify trail still exists
		assert!(CryptoTrails::<T>::contains_key(&coordination_hash));
	}

	impl_benchmark_test_suite!(CryptoTrail, crate::mock::new_test_ext(), crate::mock::Test);
} 