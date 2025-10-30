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

//! Benchmarking setup for pallet-pki

use super::*;
use frame_benchmarking::v2::*;
use frame_support::traits::{Currency, Get};

#[allow(unused)]
use crate::Pallet as PKI;

#[benchmarks]
mod benchmarks {
	use super::*;
	use frame_system::RawOrigin;

	#[benchmark]
	fn set_profile() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance to stake
		let stake_amount = T::MinimumStake::get();
		let total_balance = stake_amount + T::Currency::minimum_balance() + stake_amount; // stake + ed + extra
		let _ = T::Currency::make_free_balance_be(&caller, total_balance);

		// Prepare test data with fixed sizes
		let exchange_key = [1u8; 32];       // Sr25519/Ed25519 key
		let peer_id = [2u8; 38];       // Peer ID  
		let profile_cid = [3u8; 36];   // CID v1

		#[extrinsic_call]
		set_profile(
			RawOrigin::Signed(caller.clone()),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None, // Use default TTL
		);

		// Verify the profile was stored
		assert!(PkiProfiles::<T>::contains_key(&caller));
	}

	#[benchmark]
	fn remove_profile() {
		let caller: T::AccountId = whitelisted_caller();
		
		// Setup: Ensure caller has enough balance and create profile first
		let stake_amount = T::MinimumStake::get();
		let total_balance = stake_amount + T::Currency::minimum_balance() + stake_amount; // stake + ed + extra
		let _ = T::Currency::make_free_balance_be(&caller, total_balance);

		// Prepare test data with fixed sizes
		let exchange_key = [1u8; 32];       // Sr25519/Ed25519 key
		let peer_id = [2u8; 38];       // Peer ID  
		let profile_cid = [3u8; 36];   // CID v1

		// Setup: store profile first
		let _ = PKI::<T>::set_profile(
			RawOrigin::Signed(caller.clone()).into(),
			exchange_key,
			peer_id,
			Some(profile_cid),
			None,
		);

		#[extrinsic_call]
		remove_profile(RawOrigin::Signed(caller.clone()));

		// Verify the profile was removed
		assert!(!PkiProfiles::<T>::contains_key(&caller));
	}

	impl_benchmark_test_suite!(PKI, crate::mock::new_test_ext(), crate::mock::Test);
} 