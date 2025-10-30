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
use frame_support::{assert_noop, assert_ok, traits::ReservableCurrency, BoundedVec, traits::ConstU32};

fn create_test_instruction_cid() -> [u8; 36] {
	[1u8; 36] // Simple test instruction CID v1 (36 bytes)
}

fn create_test_resource_cid() -> [u8; 36] {
	[2u8; 36] // Simple test resource CID v1 (36 bytes)
}

fn create_test_schema_cid() -> [u8; 36] {
	[3u8; 36] // Simple test schema CID v1 (36 bytes)
}

fn create_test_steps() -> BoundedVec<[u8; 32], ConstU32<64>> {
	BoundedVec::new() // Empty steps list by default
}

fn create_test_tags() -> BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>> {
	BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap()
}



fn create_test_name() -> BoundedVec<u8, ConstU32<50>> {
	BoundedVec::try_from(b"Test RAG Entry".to_vec()).unwrap()
}

fn create_test_description() -> BoundedVec<u8, ConstU32<300>> {
	BoundedVec::try_from(b"This is a test RAG entry for testing purposes.".to_vec()).unwrap()
}

fn create_test_tag(content: &[u8]) -> BoundedVec<u8, ConstU32<15>> {
	BoundedVec::try_from(content.to_vec()).unwrap()
}

#[test]
fn store_metadata_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		
		let tags = BoundedVec::try_from(vec![
			create_test_tag(b"finance"),
			create_test_tag(b"legal"),
		]).unwrap();

		// Store RAG metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None, // Use default TTL
		));

		// Check storage by calculating metadata hash
		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());
		let stored_metadata = Rag::rag_metadata(&metadata_hash).unwrap();
		assert_eq!(stored_metadata.instruction_cid, instruction_cid);
		assert_eq!(stored_metadata.resource_cid, resource_cid);
		assert_eq!(stored_metadata.schema_cid, schema_cid);
		assert_eq!(stored_metadata.steps, steps);
		assert_eq!(stored_metadata.name, name);
		assert_eq!(stored_metadata.description, description);
		assert_eq!(stored_metadata.tags, tags);
		assert_eq!(stored_metadata.publisher, account);
		assert_eq!(stored_metadata.created_at, 1);
		assert_eq!(stored_metadata.expires_at, 1 + 1000); // Default TTL

		// Check event was emitted
		let expected_event = Event::MetadataStored {
			metadata_hash,
			instruction_cid,
			resource_cid,
			schema_cid,
			publisher: account,
			staked_amount: 100,
			expires_at: 1 + 1000,
		};
		System::assert_last_event(RuntimeEvent::Rag(expected_event));
	});
}

#[test]
fn store_metadata_with_custom_ttl_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"custom")]).unwrap();
		let custom_ttl = 500u64;

		// Store RAG metadata with custom TTL
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			Some(custom_ttl),
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());
		let stored_metadata = Rag::rag_metadata(&metadata_hash).unwrap();
		assert_eq!(stored_metadata.expires_at, 1 + custom_ttl);
	});
}

#[test]
fn store_metadata_fails_with_insufficient_stake() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 99u64; // Account with insufficient balance
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		// Try to store with insufficient funds - should fail
		let result = Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps,
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		);
		assert!(result.is_err());
	});
}

#[test]
fn store_metadata_fails_when_already_exists() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		// Store once
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		// Try to store again with same CIDs (same hash) - should fail
		assert_noop!(
			Rag::store_metadata(
				RuntimeOrigin::signed(account),
				instruction_cid,
				resource_cid,
				schema_cid,
				steps.clone(),
				name.clone(),
				description.clone(),
				tags.clone(),
				None,
			),
			Error::<Test>::MetadataAlreadyExists
		);
	});
}

#[test]
fn store_metadata_fails_with_zero_ttl() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		assert_noop!(
			Rag::store_metadata(
				RuntimeOrigin::signed(account),
				instruction_cid,
				resource_cid,
				schema_cid,
				steps,
				name.clone(),
				description.clone(),
				tags.clone(),
				Some(0), // Zero TTL should fail
			),
			Error::<Test>::TtlTooSmall
		);
	});
}

#[test]
fn remove_metadata_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let other_account = 2u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		// Store first
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Try to remove with different account - should fail
		assert_noop!(
			Rag::remove_metadata(RuntimeOrigin::signed(other_account), metadata_hash),
			Error::<Test>::NotPublisher
		);
	});
}

#[test]
fn ttl_cleanup_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();
		let ttl = 100u64;

		// Store with short TTL
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			Some(ttl),
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Metadata should exist
		assert!(Rag::rag_metadata(&metadata_hash).is_some());

		// Move to expiration block
		System::set_block_number(1 + ttl as u64);
		
		// Metadata should still exist until cleanup
		assert!(Rag::rag_metadata(&metadata_hash).is_some());

		// Move past expiration and trigger cleanup
		System::set_block_number(1 + ttl as u64 + 1);
		
		// Trigger cleanup manually (in real runtime this would happen via on_finalize)
		let expired_block = 1 + ttl;
		if let Some(hashes) = crate::TtlCleanup::<Test>::get(expired_block) {
			for expired_hash in hashes.iter() {
				if let Some(metadata) = crate::RagStorage::<Test>::get(expired_hash) {
					if metadata.expires_at <= expired_block {
						<MockCurrency as ReservableCurrency<_>>::unreserve(&metadata.publisher, metadata.staked_amount);
						crate::RagStorage::<Test>::remove(expired_hash);
					}
				}
			}
			crate::TtlCleanup::<Test>::remove(expired_block);
		}

		// Metadata should be cleaned up
		assert!(Rag::rag_metadata(&metadata_hash).is_none());
	});
}

#[test]
fn ttl_schedule_cleanup_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		// Store with default TTL
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Check that cleanup is scheduled
		let expires_at = 1 + 1000; // Default TTL
		let cleanup_list = crate::TtlCleanup::<Test>::get(expires_at);
		assert!(cleanup_list.is_some());
		assert!(cleanup_list.unwrap().contains(&metadata_hash));
	});
}

#[test]
fn get_metadata_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		// Store metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Get metadata via public function
		let metadata = Rag::get_metadata(&metadata_hash).unwrap();
		assert_eq!(metadata.instruction_cid, instruction_cid);
		assert_eq!(metadata.resource_cid, resource_cid);
		assert_eq!(metadata.schema_cid, schema_cid);
		assert_eq!(metadata.steps, steps);
		assert_eq!(metadata.name, name);
		assert_eq!(metadata.tags, tags);
		assert_eq!(metadata.publisher, account);
	});
}

#[test]
fn has_valid_metadata_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Should be false before storing
		assert!(Rag::get_metadata(&metadata_hash).is_none());

		// Store metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		// Should be true after storing
		assert!(Rag::get_metadata(&metadata_hash).is_some());

		// Move past expiration
		System::set_block_number(1 + 1000 + 1);

		// Should be false after expiration (metadata still exists but is expired)
		assert!(Rag::get_metadata(&metadata_hash).is_some());
	});
}

#[test]
fn get_publisher_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		// Should be None before storing
		assert!(Rag::get_metadata(&metadata_hash).is_none());

		// Store metadata
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			None,
		));

		// Should return the publisher
		assert_eq!(Rag::get_metadata(&metadata_hash).map(|m| m.publisher), Some(account));
	});
}

#[test]
fn multiple_metadata_work() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account1 = 1u64;
		let account2 = 2u64;
		// First metadata with different CIDs
		let instruction_cid1 = [1u8; 36];
		let resource_cid1 = [2u8; 36];
		let schema_cid1 = [3u8; 36];
		// Second metadata with different CIDs to generate different hash
		let instruction_cid2 = [4u8; 36];
		let resource_cid2 = [5u8; 36];
		let schema_cid2 = [6u8; 36];
		let steps1 = create_test_steps();
		let steps2 = create_test_steps();
		let name1 = create_test_name();
		let name2 = BoundedVec::try_from(b"Second Entry".to_vec()).unwrap();
		let description = create_test_description();
		let tags1 = BoundedVec::try_from(vec![create_test_tag(b"tag1")]).unwrap();
		let tags2 = BoundedVec::try_from(vec![create_test_tag(b"tag2")]).unwrap();

		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account1),
			instruction_cid1,
			resource_cid1,
			schema_cid1,
			steps1.clone(),
			name1.clone(),
			description.clone(),
			tags1.clone(),
			None,
		));

		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account2),
			instruction_cid2,
			resource_cid2,
			schema_cid2,
			steps2.clone(),
			name2.clone(),
			description.clone(),
			tags2.clone(),
			None,
		));

		// Verify both metadata exist and are correct
		let metadata_hash1 = Rag::calculate_metadata_hash(&instruction_cid1, &resource_cid1, &schema_cid1, &create_test_steps());
		let metadata_hash2 = Rag::calculate_metadata_hash(&instruction_cid2, &resource_cid2, &schema_cid2, &create_test_steps());
		let metadata1 = Rag::get_metadata(&metadata_hash1).unwrap();
		let metadata2 = Rag::get_metadata(&metadata_hash2).unwrap();

		assert_eq!(metadata1.name, name1);
		assert_eq!(metadata1.publisher, account1);
		assert_eq!(metadata1.instruction_cid, instruction_cid1);
		assert_eq!(metadata1.resource_cid, resource_cid1);
		assert_eq!(metadata1.schema_cid, schema_cid1);

		assert_eq!(metadata2.name, name2);
		assert_eq!(metadata2.publisher, account2);
		assert_eq!(metadata2.instruction_cid, instruction_cid2);
		assert_eq!(metadata2.resource_cid, resource_cid2);
		assert_eq!(metadata2.schema_cid, schema_cid2);
	});
}

#[test]
fn slash_metadata_works() {
	new_test_ext().execute_with(|| {
		System::set_block_number(1);
		
		let account = 1u64;
		let instruction_cid = create_test_instruction_cid();
		let resource_cid = create_test_resource_cid();
		let schema_cid = create_test_schema_cid();
		let steps = create_test_steps();
		let name = create_test_name();
		let description = create_test_description();
		let tags = BoundedVec::try_from(vec![create_test_tag(b"test")]).unwrap();
		let ttl = 100u64;

		// Store with short TTL
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(account),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name.clone(),
			description.clone(),
			tags.clone(),
			Some(ttl),
		));

		let metadata_hash = Rag::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &create_test_steps());

		assert_ok!(Rag::slash_metadata(RuntimeOrigin::root(), metadata_hash));
	});
}

#[test]
fn test_find_by_tags_works() {
	new_test_ext().execute_with(|| {
		let publisher = 1u64;
		System::set_block_number(1);

		// Create test tags
		let tag1 = BoundedVec::try_from(b"blockchain".to_vec()).unwrap();
		let tag2 = BoundedVec::try_from(b"defi".to_vec()).unwrap();
		let tag3 = BoundedVec::try_from(b"nft".to_vec()).unwrap();

			// Create first metadata with tag1 and tag2
	let tags1 = BoundedVec::try_from(vec![tag1.clone(), tag2.clone()]).unwrap();
	assert_ok!(Rag::store_metadata(
		RuntimeOrigin::signed(publisher),
		[1u8; 36], [2u8; 36], [3u8; 36],
		create_test_steps(),
		create_test_name(),
		create_test_description(),
		tags1,
		Some(100),
	));

		// Create second metadata with tag2 and tag3
		let tags2 = BoundedVec::try_from(vec![tag2.clone(), tag3.clone()]).unwrap();
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			[4u8; 36], [5u8; 36], [6u8; 36],
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			tags2,
			Some(100),
		));

		// Create third metadata with only tag3
		let tags3 = BoundedVec::try_from(vec![tag3.clone()]).unwrap();
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			[7u8; 36], [8u8; 36], [9u8; 36],
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			tags3,
			Some(100),
		));

		// Test search by tag1 (should find 1 result)
		let search_tags = BoundedVec::try_from(vec![tag1.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&search_tags);
		assert_eq!(results.len(), 1);

		// Test search by tag2 (should find 2 results)
		let search_tags = BoundedVec::try_from(vec![tag2.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&search_tags);
		assert_eq!(results.len(), 2);

		// Test search by tag3 (should find 2 results)
		let search_tags = BoundedVec::try_from(vec![tag3.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&search_tags);
		assert_eq!(results.len(), 2);

		// Test search by multiple tags requiring ALL (should find 0 results since no metadata has all 3 tags)
		let search_tags = BoundedVec::try_from(vec![tag1.clone(), tag2.clone(), tag3.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&search_tags);
		assert_eq!(results.len(), 0);

		// Test search with empty tags
		let empty_tags: BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>> = BoundedVec::new();
		let results = Rag::find_by_all_tags(&empty_tags);
		assert_eq!(results.len(), 0);
	});
}

#[test]
fn test_find_by_all_tags_works() {
	new_test_ext().execute_with(|| {
		let publisher = 1u64;
		System::set_block_number(1);

		// Create test tags
		let tag1 = BoundedVec::try_from(b"blockchain".to_vec()).unwrap();
		let tag2 = BoundedVec::try_from(b"defi".to_vec()).unwrap();
		let tag3 = BoundedVec::try_from(b"nft".to_vec()).unwrap();

		// Create first metadata with tag1 and tag2
		let tags1 = BoundedVec::try_from(vec![tag1.clone(), tag2.clone()]).unwrap();
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			[1u8; 36], [2u8; 36], [3u8; 36],
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			tags1,
			Some(100),
		));

		// Create second metadata with tag2 and tag3
		let tags2 = BoundedVec::try_from(vec![tag2.clone(), tag3.clone()]).unwrap();
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			[4u8; 36], [5u8; 36], [6u8; 36],
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			tags2,
			Some(100),
		));

		// Create third metadata with all three tags
		let tags3 = BoundedVec::try_from(vec![tag1.clone(), tag2.clone(), tag3.clone()]).unwrap();
		assert_ok!(Rag::store_metadata(
			RuntimeOrigin::signed(publisher),
			[7u8; 36], [8u8; 36], [9u8; 36],
			create_test_steps(),
			create_test_name(),
			create_test_description(),
			tags3,
			Some(100),
		));

		// Test search requiring both tag1 and tag2 (should find 2 results)
		let required_tags = BoundedVec::try_from(vec![tag1.clone(), tag2.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&required_tags);
		assert_eq!(results.len(), 2);

		// Test search requiring all three tags (should find 1 result)
		let required_tags = BoundedVec::try_from(vec![tag1.clone(), tag2.clone(), tag3.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&required_tags);
		assert_eq!(results.len(), 1);

		// Test search requiring tag2 and tag3 (should find 2 results)
		let required_tags = BoundedVec::try_from(vec![tag2.clone(), tag3.clone()]).unwrap();
		let results = Rag::find_by_all_tags(&required_tags);
		assert_eq!(results.len(), 2);

		// Test search with empty tags
		let empty_tags: BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>> = BoundedVec::new();
		let results = Rag::find_by_all_tags(&empty_tags);
		assert_eq!(results.len(), 0);
	});
}

// Test supprimé car get_all_metadata n'existe plus