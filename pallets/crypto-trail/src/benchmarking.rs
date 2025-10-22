use super::*;
use frame_benchmarking::v2::*;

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
		// Note: Signature verification is skipped in benchmarks (feature = "runtime-benchmarks")
		// Cryptographic operations are benchmarked separately in sp-core
		let content_cid = [1u8; 36];       // CID v1
		let encrypted_cid = [2u8; 52];      // ChaCha20-Poly1305 encrypted CID (36 + 16 tag)
		let ephemeral_pubkey = [3u8; 32];   // Ephemeral public key
		let cid_nonce = [4u8; 12];          // Nonce for CID encryption
		let content_nonce = [5u8; 12];      // Nonce for content encryption
		let substrate_signature = [6u8; 64]; // Sr25519 signature (not verified in benchmarks)

		#[extrinsic_call]
		store_trail(
			RawOrigin::Signed(caller.clone()),
			content_cid,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature,
		);

		// Verify the trail was stored
		assert!(CryptoTrails::<T>::contains_key(&content_cid));
		let stored = CryptoTrails::<T>::get(&content_cid).unwrap();
		assert_eq!(stored.creator, caller);
	}

	#[benchmark]
	fn extend_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Prepare test data with fixed sizes
		let content_cid = [1u8; 36];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		let substrate_signature = [6u8; 64];

		// Setup: Store trail first to have something to extend
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			content_cid,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature
		);

		// Get initial expiration time for verification
		let initial_expires_at = CryptoTrails::<T>::get(&content_cid).unwrap().expires_at;

		#[extrinsic_call]
		extend_trail(RawOrigin::Signed(caller), content_cid);

		// Verify trail still exists and has been extended
		assert!(CryptoTrails::<T>::contains_key(&content_cid));
		let extended = CryptoTrails::<T>::get(&content_cid).unwrap();
		assert!(extended.expires_at > initial_expires_at);
	}

	#[benchmark]
	fn ping_trail() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Prepare test data with fixed sizes
		let content_cid = [1u8; 36];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		let substrate_signature = [6u8; 64];

		// Setup: Store trail first to have something to ping
		let _ = CryptoTrail::<T>::store_trail(
			RawOrigin::Signed(caller.clone()).into(),
			content_cid,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature
		);

		#[extrinsic_call]
		ping_trail(RawOrigin::Signed(caller), content_cid);

		// Verify trail still exists (ping doesn't modify storage)
		assert!(CryptoTrails::<T>::contains_key(&content_cid));
	}

	impl_benchmark_test_suite!(CryptoTrail, crate::mock::new_test_ext(), crate::mock::Test);
} 