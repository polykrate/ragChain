use crate::{mock::*, Event};
use frame_support::{assert_noop, assert_ok};

	#[test]
	fn store_trail_works() {
		new_test_ext().execute_with(|| {
			System::set_block_number(1);
			
			let account = 1u64;
			let encrypted_cid = [1u8; 52];
			let ephemeral_pubkey = [2u8; 32];
			let cid_nonce = [3u8; 12];
			let content_nonce = [4u8; 12];
			let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store crypto trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Check storage using coordination_hash as key
		let stored_trail = CryptoTrail::crypto_trails(coordination_hash).unwrap();
		assert_eq!(stored_trail.creator, account);
		assert_eq!(stored_trail.encrypted_cid, encrypted_cid);
		assert_eq!(stored_trail.ephemeral_pubkey, ephemeral_pubkey);
		assert_eq!(stored_trail.cid_nonce, cid_nonce);
		assert_eq!(stored_trail.content_nonce, content_nonce);
		assert_eq!(stored_trail.coordination_hash, coordination_hash);
		assert_eq!(stored_trail.substrate_signature, substrate_signature);
		assert_eq!(stored_trail.created_at, 1);

		// Check event
		System::assert_last_event(Event::TrailStored {
			creator: account,
			coordination_hash,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature,
			expires_at: 1001, // current_block (1) + DefaultTtl (1000)
		}.into());
	});
}

#[test]
fn store_trail_duplicate_hash_fails() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid1 = [1u8; 52];
		let encrypted_cid2 = [7u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32]; // Same hash for both
		let substrate_signature = [6u8; 64];

		// Store first trail - should work
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid1,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Try to store second trail with same hash - should fail
		assert_noop!(
			CryptoTrail::store_trail(
				RuntimeOrigin::signed(account),
				encrypted_cid2,
				ephemeral_pubkey,
				cid_nonce,
				content_nonce,
				coordination_hash,
				substrate_signature
			),
			crate::Error::<Test>::TrailAlreadyExists
		);

		// Verify only first trail is stored
		let stored_trail = CryptoTrail::crypto_trails(coordination_hash).unwrap();
		assert_eq!(stored_trail.encrypted_cid, encrypted_cid1);
	});
}

#[test]
fn extend_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail first
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Check initial expires_at
		let initial_trail = CryptoTrail::crypto_trails(coordination_hash).unwrap();
		assert_eq!(initial_trail.expires_at, 1001); // 1 + DefaultTtl(1000)

		// Extend trail
		assert_ok!(CryptoTrail::extend_trail(
			RuntimeOrigin::signed(account),
			coordination_hash
		));

		// Check extended expires_at
		let extended_trail = CryptoTrail::crypto_trails(coordination_hash).unwrap();
		assert_eq!(extended_trail.expires_at, 181001); // 1001 + ExtensionPeriod(180000)

		// Check event
		System::assert_last_event(Event::TrailExtended {
			coordination_hash,
			new_expires_at: 181001,
		}.into());
	});
}

#[test]
fn extend_trail_nonexistent_fails() {
	new_test_ext().execute_with(|| {
		let account = 1u64;
		let coordination_hash = [5u8; 32];

		// Try to extend non-existent trail
		assert_noop!(
			CryptoTrail::extend_trail(
				RuntimeOrigin::signed(account),
				coordination_hash
			),
			crate::Error::<Test>::TrailNotFound
		);
	});
}

#[test]
fn ping_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail first
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Ping trail
		assert_ok!(CryptoTrail::ping_trail(
			RuntimeOrigin::signed(account),
			coordination_hash
		));

		// Should emit TrailStored event with current data
		System::assert_last_event(Event::TrailStored {
			creator: account,
			coordination_hash,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature,
			expires_at: 1001, // original expiration
		}.into());
	});
}

#[test]
fn ping_trail_nonexistent_fails() {
	new_test_ext().execute_with(|| {
		let account = 1u64;
		let coordination_hash = [5u8; 32];

		// Try to ping non-existent trail
		assert_noop!(
			CryptoTrail::ping_trail(
				RuntimeOrigin::signed(account),
				coordination_hash
			),
			crate::Error::<Test>::TrailNotFound
		);
	});
}

#[test]
fn get_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Initially no trail
		assert_eq!(CryptoTrail::get_trail(&coordination_hash), None);

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Get trail using public function
		let trail = CryptoTrail::get_trail(&coordination_hash).unwrap();
		assert_eq!(trail.creator, account);
		assert_eq!(trail.encrypted_cid, encrypted_cid);
		assert_eq!(trail.coordination_hash, coordination_hash);
	});
}

#[test]
fn get_creator_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Get creator using public function
		let creator = CryptoTrail::get_creator(&coordination_hash).unwrap();
		assert_eq!(creator, account);
	});
}

#[test]
fn get_ephemeral_pubkey_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Get ephemeral pubkey using public function
		let key = CryptoTrail::get_ephemeral_pubkey(&coordination_hash).unwrap();
		assert_eq!(key, ephemeral_pubkey);
	});
}

#[test]
fn get_encrypted_cid_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Get encrypted CID using public function
		let cid = CryptoTrail::get_encrypted_cid(&coordination_hash).unwrap();
		assert_eq!(cid, encrypted_cid);
	});
}

#[test]
fn get_signature_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let encrypted_cid = [1u8; 52];
		let ephemeral_pubkey = [2u8; 32];
		let cid_nonce = [3u8; 12];
		let content_nonce = [4u8; 12];
		let coordination_hash = [5u8; 32];
		let substrate_signature = [6u8; 64];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			coordination_hash,
			substrate_signature
		));

		// Get signature using public function
		let sig = CryptoTrail::get_signature(&coordination_hash).unwrap();
		assert_eq!(sig, substrate_signature);
	});
} 