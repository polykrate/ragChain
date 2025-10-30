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
use frame_support::BoundedVec;
// Import vec! pour les benchmarks (recommandé par FRAME)
use scale_info::prelude::vec;

#[allow(unused)]
use crate::Pallet as Rag;

#[benchmarks]
mod benchmarks {
	use super::*;
	use frame_system::RawOrigin;


	#[benchmark]
	fn store_metadata() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance to stake
		let stake_amount = T::MinimumStake::get();
		let _ = T::Currency::make_free_balance_be(&caller, stake_amount * 10u32.into());

		// Prepare test data with BoundedVec
		let instruction_cid = [1u8; 36];
		let resource_cid = [2u8; 36];
		let schema_cid = [3u8; 36];
		let steps = BoundedVec::new(); // Empty steps for benchmark
		let name = BoundedVec::try_from(b"Benchmark Test Entry".to_vec()).unwrap();
		let description = BoundedVec::try_from(b"This is a benchmark test RAG entry.".to_vec()).unwrap();
		let tags = {
			let tag1 = BoundedVec::try_from(b"finance".to_vec()).unwrap();
			let tag2 = BoundedVec::try_from(b"legal".to_vec()).unwrap();
			BoundedVec::try_from(vec![tag1, tag2]).unwrap()
		};

		#[extrinsic_call]
		store_metadata(
			RawOrigin::Signed(caller),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name,
			description,
			tags,
			None, // Use default TTL
		);

		// Verify the metadata was stored
		let metadata_hash = Pallet::<T>::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &steps);
		assert!(RagStorage::<T>::contains_key(&metadata_hash));
	}

	#[benchmark]
	fn slash_metadata() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance and create metadata first
		let stake_amount = T::MinimumStake::get();
		let _ = T::Currency::make_free_balance_be(&caller, stake_amount * 10u32.into());

		// Setup: Ensure treasury account exists (required for slash to transfer stake)
		let treasury_account = T::TreasuryAccount::get();
		let _ = T::Currency::make_free_balance_be(&treasury_account, stake_amount);

		// Prepare test data with BoundedVec
		let instruction_cid = [1u8; 36];
		let resource_cid = [2u8; 36];
		let schema_cid = [3u8; 36];
		let steps = BoundedVec::new(); // Empty steps for benchmark
		let name = BoundedVec::try_from(b"Benchmark Test Entry".to_vec()).unwrap();
		let description = BoundedVec::try_from(b"This is a benchmark test RAG entry.".to_vec()).unwrap();
		let tags = {
			let tag = BoundedVec::try_from(b"test".to_vec()).unwrap();
			BoundedVec::try_from(vec![tag]).unwrap()
		};

		// Setup: Store metadata first so we can slash it
		let _ = Rag::<T>::store_metadata(
			RawOrigin::Signed(caller.clone()).into(),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name,
			description,
			tags,
			None,
		);

		let metadata_hash = Pallet::<T>::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &steps);

		#[extrinsic_call]
		slash_metadata(RawOrigin::Root, metadata_hash);

		// Verify the metadata was removed
		assert!(!RagStorage::<T>::contains_key(&metadata_hash));
	}

	#[benchmark]
	fn remove_metadata() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance and create metadata first
		let stake_amount = T::MinimumStake::get();
		let _ = T::Currency::make_free_balance_be(&caller, stake_amount * 10u32.into());

		// Prepare test data
		let instruction_cid = [1u8; 36];
		let resource_cid = [2u8; 36];
		let schema_cid = [3u8; 36];
		let steps = BoundedVec::new(); // Empty steps for benchmark
		let name = BoundedVec::try_from(b"Benchmark Test Entry".to_vec()).unwrap();
		let description = BoundedVec::try_from(b"This is a benchmark test RAG entry.".to_vec()).unwrap();
		let tags = {
			let tag = BoundedVec::try_from(b"test".to_vec()).unwrap();
			BoundedVec::try_from(vec![tag]).unwrap()
		};

		// Setup: Store metadata first so we can remove it
		let _ = Rag::<T>::store_metadata(
			RawOrigin::Signed(caller.clone()).into(),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name,
			description,
			tags,
			None,
		);

		let metadata_hash = Pallet::<T>::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &steps);

	#[extrinsic_call]
	remove_metadata(RawOrigin::Signed(caller.clone()), metadata_hash);

	// Verify the metadata was removed
	assert!(!RagStorage::<T>::contains_key(&metadata_hash));
}

	#[benchmark]
	fn extend_metadata() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance for initial stake + extension
		let stake_amount = T::MinimumStake::get();
		let _ = T::Currency::make_free_balance_be(&caller, stake_amount * 1000u32.into());

		// Prepare test data
		let instruction_cid = [1u8; 36];
		let resource_cid = [2u8; 36];
		let schema_cid = [3u8; 36];
		let steps = BoundedVec::new();
		let name = BoundedVec::try_from(b"Extend Test".to_vec()).unwrap();
		let description = BoundedVec::try_from(b"Test extending metadata TTL.".to_vec()).unwrap();
		let tags = {
			let tag = BoundedVec::try_from(b"extend".to_vec()).unwrap();
			BoundedVec::try_from(vec![tag]).unwrap()
		};

		// Setup: Store metadata first
		let _ = Rag::<T>::store_metadata(
			RawOrigin::Signed(caller.clone()).into(),
			instruction_cid,
			resource_cid,
			schema_cid,
			steps.clone(),
			name,
			description,
			tags,
			None,
		);

		let metadata_hash = Pallet::<T>::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &steps);
		
		// Get initial expiration for verification
		let initial_expires_at = RagStorage::<T>::get(&metadata_hash).unwrap().expires_at;

		#[extrinsic_call]
		extend_metadata(RawOrigin::Signed(caller.clone()), metadata_hash);

		// Verify metadata still exists and was extended
		assert!(RagStorage::<T>::contains_key(&metadata_hash));
		let extended = RagStorage::<T>::get(&metadata_hash).unwrap();
		assert!(extended.expires_at > initial_expires_at);
	}

	impl_benchmark_test_suite!(Rag, crate::mock::new_test_ext(), crate::mock::Test);
}