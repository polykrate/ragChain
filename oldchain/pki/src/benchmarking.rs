//! Benchmarking setup for pallet-pki

use super::*;
use frame::{deps::frame_benchmarking::v2::*, prelude::*, traits::Currency};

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