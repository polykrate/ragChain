use frame_support::{
	derive_impl,
	parameter_types,
	traits::{ConstU32, ConstU64},
	weights::constants::RocksDbWeight,
};
use frame_system::GenesisConfig;
use sp_runtime::{
	traits::{IdentityLookup}, 
	BuildStorage,
};
use sp_core::H256;

type Block = frame_system::mocking::MockBlock<Test>;

// Configure a mock runtime to test the pallet.
frame_support::construct_runtime!(
	pub enum Test {
		System: frame_system,
		CryptoTrail: crate,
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
	pub const DefaultTtl: u32 = 1000; // 1000 blocks
	pub const TrailExtensionPeriod: u32 = 180000; // 6 months in blocks (assuming 6s per block)
}

impl crate::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = ();
	type DefaultTtl = DefaultTtl;
	type ExtensionPeriod = TrailExtensionPeriod;
}

pub fn new_test_ext() -> sp_io::TestExternalities {
	GenesisConfig::<Test>::default().build_storage().unwrap().into()
} 