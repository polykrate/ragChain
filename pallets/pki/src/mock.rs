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

use frame_support::{
	derive_impl,
	parameter_types,
	traits::{ConstU32, ConstU64, Currency, ReservableCurrency},
	weights::constants::RocksDbWeight,
};
use frame_system::GenesisConfig;
use sp_runtime::{
	traits::{IdentityLookup}, 
	BuildStorage,
	DispatchError,
	TokenError
};
use sp_core::H256;
use parity_scale_codec::{Encode, Decode};

type Block = frame_system::mocking::MockBlock<Test>;

// Configure a mock runtime to test the pallet.
frame_support::construct_runtime!(
	pub enum Test {
		System: frame_system,
		PKI: crate,
	}
);

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type AccountId = u64;
	type Lookup = IdentityLookup<Self::AccountId>;
	type Block = Block;
	type BlockHashCount = ConstU64<250>;
	type DbWeight = RocksDbWeight;
}

parameter_types! {
	pub const MinimumStake: u64 = 1000;
	pub const DefaultTtl: u32 = 1000; // 1000 blocks for testing
	pub const MaxAccountsPerCleanup: u32 = 10; // Maximum accounts per cleanup batch
}

// Mock currency for testing
pub struct MockCurrency;

impl Currency<u64> for MockCurrency {
	type Balance = u64;
	type PositiveImbalance = ();
	type NegativeImbalance = ();

	fn total_balance(_who: &u64) -> Self::Balance { 100_000 }
	fn can_slash(_who: &u64, _value: Self::Balance) -> bool { true }
	fn total_issuance() -> Self::Balance { 1_000_000 }
	fn minimum_balance() -> Self::Balance { 1 }
	fn burn(_amount: Self::Balance) -> Self::PositiveImbalance { () }
	fn issue(_amount: Self::Balance) -> Self::NegativeImbalance { () }
	fn free_balance(who: &u64) -> Self::Balance { 
		if *who == 99 { 0 } else { 100_000 } 
	}
	fn ensure_can_withdraw(_who: &u64, _amount: Self::Balance, _reasons: frame_support::traits::WithdrawReasons, _new_balance: Self::Balance) -> frame_support::dispatch::DispatchResult { Ok(()) }
	fn transfer(_source: &u64, _dest: &u64, _value: Self::Balance, _existence_requirement: frame_support::traits::ExistenceRequirement) -> frame_support::dispatch::DispatchResult { Ok(()) }
	fn slash(_who: &u64, _value: Self::Balance) -> (Self::NegativeImbalance, Self::Balance) { ((), 0) }
	fn deposit_into_existing(_who: &u64, _value: Self::Balance) -> Result<Self::PositiveImbalance, DispatchError> { Ok(()) }
	fn deposit_creating(_who: &u64, _value: Self::Balance) -> Self::PositiveImbalance { () }
	fn withdraw(_who: &u64, _value: Self::Balance, _reasons: frame_support::traits::WithdrawReasons, _liveness: frame_support::traits::ExistenceRequirement) -> Result<Self::NegativeImbalance, DispatchError> { Ok(()) }
	fn make_free_balance_be(_who: &u64, _balance: Self::Balance) -> frame_support::traits::SignedImbalance<Self::Balance, Self::PositiveImbalance> { frame_support::traits::SignedImbalance::Positive(()) }
}

use std::collections::HashMap;
use std::cell::RefCell;

thread_local! {
	static RESERVED: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
}

impl ReservableCurrency<u64> for MockCurrency {
	fn can_reserve(who: &u64, value: Self::Balance) -> bool { 
		Self::free_balance(who) >= value 
	}
	
	fn slash_reserved(_who: &u64, _value: Self::Balance) -> (Self::NegativeImbalance, Self::Balance) { ((), 0) }
	
	fn reserved_balance(who: &u64) -> Self::Balance {
		RESERVED.with(|r| r.borrow().get(who).copied().unwrap_or(0))
	}
	
	fn reserve(who: &u64, value: Self::Balance) -> frame_support::dispatch::DispatchResult {
		// Check if account has sufficient balance (account 99 has 0 balance)
		if *who == 99 || Self::free_balance(who) < value {
			return Err(DispatchError::Token(TokenError::FundsUnavailable));
		}
		
		RESERVED.with(|r| {
			let mut map = r.borrow_mut();
			let current = map.get(who).copied().unwrap_or(0);
			map.insert(*who, current + value);
		});
		Ok(())
	}
	
	fn unreserve(who: &u64, value: Self::Balance) -> Self::Balance {
		RESERVED.with(|r| {
			let mut map = r.borrow_mut();
			let current = map.get(who).copied().unwrap_or(0);
			let unreserved = current.min(value);
			if current > unreserved {
				map.insert(*who, current - unreserved);
			} else {
				map.remove(who);
			}
			unreserved
		})
	}
	
	fn repatriate_reserved(_slashed: &u64, _beneficiary: &u64, _value: Self::Balance, _status: frame_support::traits::BalanceStatus) -> Result<Self::Balance, DispatchError> { Ok(0) }
}

impl crate::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type Currency = MockCurrency;
	type MinimumStake = MinimumStake;
	type DefaultTtl = DefaultTtl;
	type MaxAccountsPerCleanup = MaxAccountsPerCleanup;
}

// Build genesis storage according to the mock runtime.
pub fn new_test_ext() -> sp_io::TestExternalities {
	GenesisConfig::<Test>::default().build_storage().unwrap().into()
} 