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
	traits::{ConstU32, ConstU64},
	weights::constants::RocksDbWeight,
};
use frame_system::GenesisConfig;
use sp_runtime::{
	traits::IdentityLookup, 
	BuildStorage,
	AccountId32,
};
use sp_core::Pair;

// Configure a mock runtime to test the pallet.
frame_support::construct_runtime!(
	pub enum Test {
		System: frame_system,
		Balances: pallet_balances,
		CryptoTrail: crate,
	}
);

type Block = frame_system::mocking::MockBlock<Test>;

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type AccountId = AccountId32;
	type Lookup = IdentityLookup<Self::AccountId>;
	type Block = Block;
	type BlockHashCount = ConstU64<250>;
	type DbWeight = RocksDbWeight;
	type AccountData = pallet_balances::AccountData<u64>;
}

parameter_types! {
	pub const ExistentialDeposit: u64 = 1;
	pub const DefaultTtl: u32 = 1000; // 1000 blocks
	pub const TrailExtensionPeriod: u32 = 180000; // 6 months in blocks (assuming 6s per block)
	pub const MinimumStake: u64 = 100; // Minimum stake for anti-spam
}

impl pallet_balances::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type Balance = u64;
	type DustRemoval = ();
	type ExistentialDeposit = ExistentialDeposit;
	type AccountStore = System;
	type ReserveIdentifier = [u8; 8];
	type RuntimeHoldReason = ();
	type RuntimeFreezeReason = ();
	type FreezeIdentifier = ();
	type MaxLocks = ConstU32<50>;
	type MaxReserves = ConstU32<50>;
	type MaxFreezes = ConstU32<50>;
	type DoneSlashHandler = ();
}

impl crate::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type Currency = Balances;
	type MinimumStake = MinimumStake;
	type DefaultTtl = DefaultTtl;
	type ExtensionPeriod = TrailExtensionPeriod;
}

pub fn new_test_ext() -> sp_io::TestExternalities {
	let mut t = GenesisConfig::<Test>::default().build_storage().unwrap();
	
	// Give all test accounts some initial balance
	let balances = vec![
		(sp_core::sr25519::Pair::from_string("//Alice", None).unwrap().public().into(), 10000),
		(sp_core::sr25519::Pair::from_string("//Bob", None).unwrap().public().into(), 10000),
	];
	
	pallet_balances::GenesisConfig::<Test> {
		balances,
		dev_accounts: Default::default(),
	}
	.assimilate_storage(&mut t)
	.unwrap();
	
	t.into()
} 