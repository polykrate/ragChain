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

use crate::{mock::*, Event};
use frame_support::{assert_noop, assert_ok};
use sp_core::{crypto::Pair, sr25519};
use sp_runtime::AccountId32;

// Helper function to create Alice's account and sign a message
fn alice_account_and_sign(content_hash: &[u8; 32]) -> (AccountId32, [u8; 64]) {
	let alice_pair = sr25519::Pair::from_string("//Alice", None).unwrap();
	let alice_public = alice_pair.public();
	let alice_account: AccountId32 = alice_public.into();
	
	// Create the wrapped message that signRaw() would produce
	let wrapped_message = [b"<Bytes>".as_ref(), &content_hash[..], b"</Bytes>".as_ref()].concat();
	
	// Sign with Alice's keypair
	let signature = alice_pair.sign(&wrapped_message);
	let substrate_signature: [u8; 64] = signature.0;
	
	(alice_account, substrate_signature)
}

#[test]
fn store_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store crypto trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Check storage using content_hash as key
		let stored_trail = CryptoTrail::crypto_trails(content_hash).unwrap();
		assert_eq!(stored_trail.creator, account);
		assert_eq!(stored_trail.encrypted_cid, encrypted_cid);
		assert_eq!(stored_trail.ephemeral_pubkey, ephemeral_pubkey);
		assert_eq!(stored_trail.cid_nonce, cid_nonce);
		assert_eq!(stored_trail.content_nonce, content_nonce);
		assert_eq!(stored_trail.content_hash, content_hash);
		assert_eq!(stored_trail.substrate_signature, substrate_signature);
		assert_eq!(stored_trail.created_at, 1);

		// Check event
		System::assert_last_event(Event::TrailStored {
			creator: account,
			content_hash,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature,
			staked_amount: 100, // MinimumStake from mock
			expires_at: 1001, // current_block (1) + DefaultTtl (1000)
		}.into());
	});
}

#[test]
fn store_trail_duplicate_cid_fails() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32]; // Same CID for both
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid1 = [2u8; 52];
		let encrypted_cid2 = [7u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store first trail - should work
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid1,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Try to store second trail with same CID - should fail
		assert_noop!(
			CryptoTrail::store_trail(
				RuntimeOrigin::signed(account),
				encrypted_cid2,
				ephemeral_pubkey,
				cid_nonce,
				content_nonce,
				content_hash,
				substrate_signature
			),
			crate::Error::<Test>::TrailAlreadyExists
		);

		// Verify only first trail is stored
		let stored_trail = CryptoTrail::crypto_trails(content_hash).unwrap();
		assert_eq!(stored_trail.encrypted_cid, encrypted_cid1);
	});
}

#[test]
fn extend_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail first
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

	// Check initial expires_at and staked amount
	let initial_trail = CryptoTrail::crypto_trails(content_hash).unwrap();
	assert_eq!(initial_trail.expires_at, 1001); // 1 + DefaultTtl(1000)
	assert_eq!(initial_trail.staked_amount, 100); // MinimumStake

	// Check initial balance (10000 - 100 staked = 9900 free)
	use frame_support::traits::Currency;
	let initial_balance = Balances::free_balance(&account);
	assert_eq!(initial_balance, 9900);

	// Extend trail (requires additional 100 RAG)
	assert_ok!(CryptoTrail::extend_trail(
		RuntimeOrigin::signed(account.clone()),
		content_hash
	));

	// Check extended expires_at and total staked amount
	let extended_trail = CryptoTrail::crypto_trails(content_hash).unwrap();
	assert_eq!(extended_trail.expires_at, 181001); // 1001 + ExtensionPeriod(180000)
	assert_eq!(extended_trail.staked_amount, 200); // 100 initial + 100 extension

	// Check balance decreased by extension stake (9900 - 100 = 9800)
	let final_balance = Balances::free_balance(&account);
	assert_eq!(final_balance, 9800);

	// Check event includes additional stake
	System::assert_last_event(Event::TrailExtended {
		content_hash,
		new_expires_at: 181001,
		additional_stake: 100,
	}.into());
	});
}

#[test]
fn extend_trail_nonexistent_fails() {
	new_test_ext().execute_with(|| {
		let content_hash = [5u8; 32];
		let (account, _) = alice_account_and_sign(&content_hash);

		// Try to extend non-existent trail
		assert_noop!(
			CryptoTrail::extend_trail(
				RuntimeOrigin::signed(account),
				content_hash
			),
			crate::Error::<Test>::TrailNotFound
		);
	});
}

#[test]
fn extend_trail_by_third_party_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (alice, substrate_signature) = alice_account_and_sign(&content_hash);
		
		// Bob will extend Alice's trail
		let bob_pair = sr25519::Pair::from_string("//Bob", None).unwrap();
		let bob_account: AccountId32 = bob_pair.public().into();
		
		// Alice stores trail (stakes 100)
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(alice.clone()),
			[2u8; 52],
			[3u8; 32],
			[4u8; 12],
			[5u8; 12],
			content_hash,
			substrate_signature
		));

		// Bob extends Alice's trail (stakes 100 from his balance)
		use frame_support::traits::Currency;
		let bob_initial_balance = Balances::free_balance(&bob_account);
		assert_eq!(bob_initial_balance, 10000);
		
		assert_ok!(CryptoTrail::extend_trail(
			RuntimeOrigin::signed(bob_account.clone()),
			content_hash
		));

		// Bob's balance decreased
		let bob_after_balance = Balances::free_balance(&bob_account);
		assert_eq!(bob_after_balance, 9900); // 10000 - 100

		// Trail total stake is 200 (Alice 100 + Bob 100)
		let trail = CryptoTrail::crypto_trails(content_hash).unwrap();
		assert_eq!(trail.staked_amount, 200);
		assert_eq!(trail.creator, alice); // Creator unchanged

		// When trail expires, Alice gets ALL 200 back (not Bob!)
	});
}

#[test]
fn extend_trail_insufficient_balance_fails() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		
		// Store trail (stakes 100)
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			[2u8; 52],
			[3u8; 32],
			[4u8; 12],
			[5u8; 12],
			content_hash,
			substrate_signature
		));

		// Drain account leaving only 50 (not enough for 100 extension stake)
		use frame_support::traits::Currency;
		let _ = Balances::slash(&account, 9850); // 10000 - 100 (staked) - 50 (remaining)

		// Try to extend - should fail
		assert_noop!(
			CryptoTrail::extend_trail(
				RuntimeOrigin::signed(account),
				content_hash
			),
			crate::Error::<Test>::InsufficientBalance
		);
	});
}

#[test]
fn ping_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail first
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Ping trail
		assert_ok!(CryptoTrail::ping_trail(
			RuntimeOrigin::signed(account.clone()),
			content_hash
		));

		// Should emit TrailStored event with current data
		System::assert_last_event(Event::TrailStored {
			creator: account,
			content_hash,
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			substrate_signature,
			staked_amount: 100, // MinimumStake from mock
			expires_at: 1001, // original expiration
		}.into());
	});
}

#[test]
fn ping_trail_nonexistent_fails() {
	new_test_ext().execute_with(|| {
		let content_hash = [5u8; 32];
		let (account, _) = alice_account_and_sign(&content_hash);

		// Try to ping non-existent trail
		assert_noop!(
			CryptoTrail::ping_trail(
				RuntimeOrigin::signed(account),
				content_hash
			),
			crate::Error::<Test>::TrailNotFound
		);
	});
}

#[test]
fn get_trail_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Initially no trail
		assert_eq!(CryptoTrail::get_trail(&content_hash), None);

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Get trail using public function
		let trail = CryptoTrail::get_trail(&content_hash).unwrap();
		assert_eq!(trail.creator, account);
		assert_eq!(trail.encrypted_cid, encrypted_cid);
		assert_eq!(trail.content_hash, content_hash);
	});
}

#[test]
fn get_creator_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Get creator using public function
		let creator = CryptoTrail::get_creator(&content_hash).unwrap();
		assert_eq!(creator, account);
	});
}

#[test]
fn get_ephemeral_pubkey_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Get ephemeral pubkey using public function
		let key = CryptoTrail::get_ephemeral_pubkey(&content_hash).unwrap();
		assert_eq!(key, ephemeral_pubkey);
	});
}

#[test]
fn get_encrypted_cid_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Get encrypted CID using public function
		let cid = CryptoTrail::get_encrypted_cid(&content_hash).unwrap();
		assert_eq!(cid, encrypted_cid);
	});
}

#[test]
fn get_signature_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let content_hash = [1u8; 32];
		let (account, substrate_signature) = alice_account_and_sign(&content_hash);
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];

		// Store trail
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(account),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));

		// Get signature using public function
		let sig = CryptoTrail::get_signature(&content_hash).unwrap();
		assert_eq!(sig, substrate_signature);
	});
}

#[test]
fn store_trail_with_real_signature_verification() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		// Use Alice's known keypair from sr25519 keyring
		let alice_pair = sr25519::Pair::from_string("//Alice", None).unwrap();
		let alice_public = alice_pair.public();
		let alice_account: AccountId32 = alice_public.into();
		
		// Prepare test data
		let content_hash = [1u8; 32];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		
		// Create the wrapped message that signRaw() would produce
		let wrapped_message = [b"<Bytes>".as_ref(), &content_hash[..], b"</Bytes>".as_ref()].concat();
		
		// Sign with Alice's keypair
		let signature = alice_pair.sign(&wrapped_message);
		let substrate_signature: [u8; 64] = signature.0;
		
		// Verify signature is valid before storing
		assert!(sr25519::Pair::verify(&signature, &wrapped_message, &alice_public));
		
		// Store crypto trail - signature will be verified by the pallet
		assert_ok!(CryptoTrail::store_trail(
			RuntimeOrigin::signed(alice_account.clone()),
			encrypted_cid,
			ephemeral_pubkey,
			cid_nonce,
			content_nonce,
			content_hash,
			substrate_signature
		));
		
		// Verify storage
		let stored_trail = CryptoTrail::crypto_trails(content_hash).unwrap();
		assert_eq!(stored_trail.creator, alice_account);
		assert_eq!(stored_trail.content_hash, content_hash);
		assert_eq!(stored_trail.substrate_signature, substrate_signature);
		
		// Verify the signature is still valid for the stored content_hash
		let verify_message = [b"<Bytes>".as_ref(), &stored_trail.content_hash[..], b"</Bytes>".as_ref()].concat();
		let stored_signature = sr25519::Signature::from_raw(stored_trail.substrate_signature);
		assert!(sr25519::Pair::verify(&stored_signature, &verify_message, &alice_public));
	});
}

#[test]
#[cfg(not(feature = "runtime-benchmarks"))]
fn store_trail_with_invalid_signature_fails() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		// Use Alice's account
		let alice_pair = sr25519::Pair::from_string("//Alice", None).unwrap();
		let alice_public = alice_pair.public();
		let alice_account: AccountId32 = alice_public.into();
		
		// Prepare test data
		let content_hash = [1u8; 32];
		let encrypted_cid = [2u8; 52];
		let ephemeral_pubkey = [3u8; 32];
		let cid_nonce = [4u8; 12];
		let content_nonce = [5u8; 12];
		
		// Create an INVALID signature (just random bytes)
		let invalid_signature = [99u8; 64];
		
		// Try to store crypto trail with invalid signature - should fail
		assert_noop!(
			CryptoTrail::store_trail(
				RuntimeOrigin::signed(alice_account),
				encrypted_cid,
				ephemeral_pubkey,
				cid_nonce,
				content_nonce,
				content_hash,
				invalid_signature
			),
			crate::Error::<Test>::InvalidSignature
		);
	});
}
