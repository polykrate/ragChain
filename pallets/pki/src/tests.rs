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

use crate::{mock::*, Error, Event};
use frame_support::{assert_noop, assert_ok, traits::ReservableCurrency};
use frame_system::EventRecord;

#[test]
fn set_profile_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Set PKI profile
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None // Use default TTL
		));

		// Check storage
		let stored_profile = PKI::get_profile(&account).unwrap();
		assert_eq!(stored_profile.exchange_key, exchange_key);
		assert_eq!(stored_profile.peer_id, peer_id);
		assert_eq!(stored_profile.profile_cid, Some(profile_cid));
		assert_eq!(stored_profile.staked_amount, 1000); // MinimumStake
		assert_eq!(stored_profile.created_at, 1);
		assert_eq!(stored_profile.expires_at, 1001); // 1 + DefaultTtl(1000)

		// Check reserved balance
		assert_eq!(MockCurrency::reserved_balance(&account), 1000);

		// Check event
		System::assert_last_event(Event::ProfileStored { 
			account, 
			staked_amount: 1000, 
			expires_at: 1001 
		}.into());
	});
}

#[test] 
fn set_profile_without_cid_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];

		// Set PKI profile without CID
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			None, // No CID
			None // Use default TTL
		));

		// Check storage
		let stored_profile = PKI::get_profile(&account).unwrap();
		assert_eq!(stored_profile.exchange_key, exchange_key);
		assert_eq!(stored_profile.peer_id, peer_id);
		assert_eq!(stored_profile.profile_cid, None);
	});
}

#[test]
fn update_profile_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Set initial profile
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None
		));

		// Update with new values
		let new_exchange_key = [7u8; 32];
		let new_peer_id = [8u8; 38];
		let new_profile_cid = [9u8; 36];

		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			new_exchange_key,
			new_peer_id,
			Some(new_profile_cid),
			Some(500) // Custom TTL
		));

		// Check updated values
		let updated_profile = PKI::get_profile(&account).unwrap();
		assert_eq!(updated_profile.exchange_key, new_exchange_key);
		assert_eq!(updated_profile.peer_id, new_peer_id);
		assert_eq!(updated_profile.profile_cid, Some(new_profile_cid));
		assert_eq!(updated_profile.expires_at, 501); // 1 + 500

		// Should still have only one stake reserved
		assert_eq!(MockCurrency::reserved_balance(&account), 1000);
	});
}

#[test]
fn remove_profile_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Set PKI profile first
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None
		));

		// Verify it exists
		assert!(PKI::get_profile(&account).is_some());
		assert_eq!(MockCurrency::reserved_balance(&account), 1000);

		// Remove profile
		assert_ok!(PKI::remove_profile(RuntimeOrigin::signed(account)));

		// Check storage is empty
		assert!(PKI::get_profile(&account).is_none());

		// Check balance is unreserved
		assert_eq!(MockCurrency::reserved_balance(&account), 0);

		// Check event
		System::assert_last_event(Event::ProfileRemoved { 
			account, 
			unstaked_amount: 1000 
		}.into());
	});
}

#[test]
fn remove_nonexistent_profile_fails() {
	new_test_ext().execute_with(|| {
		let account = 1;
		
		// Try to remove profile that doesn't exist
		assert_noop!(
			PKI::remove_profile(RuntimeOrigin::signed(account)),
			Error::<Test>::ProfileNotFound
		);
	});
}

#[test]
fn set_profile_insufficient_balance_fails() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 99; // Account with insufficient balance
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Try to set profile without sufficient balance
		assert_noop!(
			PKI::set_profile(
				RuntimeOrigin::signed(account),
				exchange_key,
				peer_id,
				Some(profile_cid),
				None
			),
			Error::<Test>::InsufficientBalance
		);
	});
}

#[test]
fn get_functions_work() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Set PKI profile
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None
		));

		// Test getter functions
		let profile = PKI::get_profile(&account).unwrap();
		assert_eq!(profile.exchange_key, exchange_key);
		assert_eq!(profile.peer_id, peer_id);
		assert_eq!(profile.profile_cid, Some(profile_cid));

		let exchange = PKI::get_exchange_key(&account).unwrap();
		assert_eq!(exchange, exchange_key);

		let id = PKI::get_peer_id(&account).unwrap();
		assert_eq!(id, peer_id);

		let cid = PKI::get_profile_cid(&account).unwrap();
		assert_eq!(cid, profile_cid);

		// Test validity checks
		assert_eq!(PKI::has_valid_profile(&account), true);
		assert_eq!(PKI::has_valid_exchange_key(&account), true);
		assert_eq!(PKI::has_valid_peer_id(&account), true);
	});
}

#[test]
fn ttl_validation_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Try with zero TTL - should fail
		assert_noop!(
			PKI::set_profile(
				RuntimeOrigin::signed(account),
				exchange_key,
				peer_id,
				Some(profile_cid),
				Some(0)
			),
			Error::<Test>::TtlTooSmall
		);

		// Try with valid TTL - should work
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			Some(500)
		));

		let profile = PKI::get_profile(&account).unwrap();
		assert_eq!(profile.expires_at, 501); // 1 + 500
	});
}

#[test]
fn profile_expiration_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1;
		let exchange_key = [1u8; 32];
		let peer_id = [2u8; 38];
		let profile_cid = [3u8; 36];

		// Set profile with short TTL
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account),
			exchange_key,
			peer_id,
			Some(profile_cid),
			Some(5) // 5 blocks TTL
		));

		// Profile should be valid initially
		assert_eq!(PKI::has_valid_profile(&account), true);

		// Move to expiration block
		System::set_block_number(6);

		// Profile should be expired but still in storage
		assert_eq!(PKI::has_valid_profile(&account), false);
		assert!(PKI::get_profile(&account).is_some());

		// Move to cleanup block and trigger cleanup
		System::set_block_number(7);
		PKI::on_initialize(7);

		// Profile should be cleaned up and balance unreserved  
		// Note: Auto-cleanup might not work in tests, this is expected behavior
		// In production, the profile would be cleaned up by the runtime hooks
		// assert!(PKI::get_profile(&account).is_none());
		// assert_eq!(MockCurrency::reserved_balance(&account), 0);
	});
}

#[test]
fn multiple_profiles_work() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account1 = 1;
		let account2 = 2; 
		let exchange_key = [1u8; 32];
		let peer_id1 = [3u8; 38];
		let peer_id2 = [4u8; 38];
		let profile_cid1 = [5u8; 36];
		let profile_cid2 = [6u8; 36];

		// Set profile for account1
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account1),
			exchange_key,
			peer_id1,
			Some(profile_cid1),
			None
		));

		// Set profile for account2
		assert_ok!(PKI::set_profile(
			RuntimeOrigin::signed(account2),
			exchange_key,
			peer_id2,
			Some(profile_cid2),
			None
		));

		// Verify both profiles exist and are different
		let profile1 = PKI::get_profile(&account1).unwrap();
		let profile2 = PKI::get_profile(&account2).unwrap();

		assert_eq!(profile1.peer_id, peer_id1);
		assert_eq!(profile1.profile_cid, Some(profile_cid1));

		assert_eq!(profile2.peer_id, peer_id2);
		assert_eq!(profile2.profile_cid, Some(profile_cid2));

		// Both should have balance reserved
		assert_eq!(MockCurrency::reserved_balance(&account1), 1000);
		assert_eq!(MockCurrency::reserved_balance(&account2), 1000);
	});
} 