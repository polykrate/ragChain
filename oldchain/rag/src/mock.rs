use frame::{
	deps::{frame_support::weights::constants::RocksDbWeight, frame_system::GenesisConfig},
	prelude::*,
	runtime::prelude::*,
	testing_prelude::*,
	traits::{Currency, ReservableCurrency, WithdrawReasons, ExistenceRequirement, BalanceStatus},
};
use frame::runtime::prelude::TokenError;
use std::collections::HashMap;
use std::cell::RefCell;

// Configure a mock runtime to test the pallet.
#[frame_construct_runtime]
mod test_runtime {
	#[runtime::runtime]
	#[runtime::derive(
		RuntimeCall,
		RuntimeEvent,
		RuntimeError,
		RuntimeOrigin,
		RuntimeFreezeReason,
		RuntimeHoldReason,
		RuntimeSlashReason,
		RuntimeLockId,
		RuntimeTask,
		RuntimeViewFunction
	)]
	pub struct Test;

	#[runtime::pallet_index(0)]
	pub type System = frame_system;
	#[runtime::pallet_index(1)]
	pub type Rag = crate;
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type Nonce = u64;
	type Block = MockBlock<Test>;
	type BlockHashCount = ConstU64<250>;
	type DbWeight = RocksDbWeight;
}

parameter_types! {
	pub const DefaultTtl: u32 = 1000; // 1000 blocks for testing
	pub const MinimumStake: u64 = 100; // 100 units minimum stake for testing
	pub const TreasuryAccount: u64 = 1000; // Treasury account for testing
}

// Mock currency implementation for testing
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
		if *who == 99 { 0 } else { 100_000 } // Account 99 has no balance for testing insufficient funds
	}
	fn ensure_can_withdraw(
		_who: &u64,
		_amount: Self::Balance,
		_reasons: WithdrawReasons,
		_new_balance: Self::Balance,
	) -> DispatchResult { Ok(()) }
	fn transfer(
		_source: &u64,
		_dest: &u64,
		_value: Self::Balance,
		_existence_requirement: ExistenceRequirement,
	) -> DispatchResult { Ok(()) }
	fn slash(_who: &u64, _value: Self::Balance) -> (Self::NegativeImbalance, Self::Balance) {
		((), 0)
	}
	fn deposit_into_existing(
		_who: &u64,
		_value: Self::Balance,
	) -> Result<Self::PositiveImbalance, DispatchError> {
		Ok(())
	}
	fn deposit_creating(_who: &u64, _value: Self::Balance) -> Self::PositiveImbalance {
		()
	}
	fn withdraw(
		_who: &u64,
		_value: Self::Balance,
		_reasons: WithdrawReasons,
		_liveness: ExistenceRequirement,
	) -> Result<Self::NegativeImbalance, DispatchError> {
		Ok(())
	}
	fn make_free_balance_be(
		_who: &u64,
		_balance: Self::Balance,
	) -> frame::traits::SignedImbalance<Self::Balance, Self::PositiveImbalance> {
		frame::traits::SignedImbalance::Positive(())
	}
}

thread_local! {
	static RESERVED: RefCell<HashMap<u64, u64>> = RefCell::new(HashMap::new());
}

impl ReservableCurrency<u64> for MockCurrency {
	fn can_reserve(who: &u64, value: Self::Balance) -> bool {
		Self::free_balance(who) >= value
	}
	fn slash_reserved(
		_who: &u64,
		_value: Self::Balance,
	) -> (Self::NegativeImbalance, Self::Balance) {
		((), 0)
	}
	fn reserved_balance(who: &u64) -> Self::Balance {
		RESERVED.with(|r| r.borrow().get(who).copied().unwrap_or(0))
	}
	fn reserve(who: &u64, value: Self::Balance) -> DispatchResult {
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
	fn repatriate_reserved(
		_slashed: &u64,
		_beneficiary: &u64,
		_value: Self::Balance,
		_status: BalanceStatus,
	) -> Result<Self::Balance, DispatchError> { Ok(0) }
}

impl crate::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type Currency = MockCurrency;
	type MinimumStake = MinimumStake;
	type TreasuryAccount = TreasuryAccount;
	type DefaultTtl = DefaultTtl;
}

// Build genesis storage according to the mock runtime.
pub fn new_test_ext() -> TestState {
	GenesisConfig::<Test>::default().build_storage().unwrap().into()
} 