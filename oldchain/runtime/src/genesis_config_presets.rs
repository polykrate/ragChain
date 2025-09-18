use crate::{
	AccountId, BalancesConfig, CollatorSelectionConfig, ParachainInfoConfig, PolkadotXcmConfig,
	RuntimeGenesisConfig, SessionConfig, SessionKeys, SudoConfig, EXISTENTIAL_DEPOSIT,
};

use alloc::{vec, vec::Vec};

use polkadot_sdk::{staging_xcm as xcm, *};

use cumulus_primitives_core::ParaId;
use frame_support::build_struct_json_patch;
use parachains_common::AuraId;
use serde_json::Value;
use sp_genesis_builder::PresetId;
use sp_keyring::Sr25519Keyring;
use sp_core::crypto::Ss58Codec;

/// The default XCM version to set in genesis config.
const SAFE_XCM_VERSION: u32 = xcm::prelude::XCM_VERSION;
/// Parachain id used for genesis config presets of parachain template.
#[docify::export_content]
pub const PARACHAIN_ID: u32 = 1000;

/// New sudo account
const SUDO_ACCOUNT: &str = "5C4kKzKyDuZTu3Qa89soZWdRfFRJzvTjVVDTNqAKPuzXcaRa";

/// Default endowed accounts
const DEFAULT_ENDOWED_ACCOUNTS: &[&str] = &[
	"5CLqgPWHnzKw7eF7pL8bV7kuV6FyJ3fFtJyGA7592jrrF1oM",
	"5DXBoe8maXbydrgqiKX1PCY9PS19Kfaq59vrroiXp4se7MgU",
	"5FFPXKatzNDRMDnicx64Vm9uxz14MvjpQKYdfoNMnpCwZGkr",
	"5FXF7KY1s8uoyio3JfGRHBLWbaNVQKAF2qNt3sgSMUD6EaQY",
];

/// Generate the session keys from individual elements.
///
/// The input must be a tuple of individual keys (a single arg for now since we have just one key).
pub fn template_session_keys(keys: AuraId) -> SessionKeys {
	SessionKeys { aura: keys }
}

fn testnet_genesis(
	invulnerables: Vec<(AccountId, AuraId)>,
	endowed_accounts: Vec<AccountId>,
	root: AccountId,
	id: ParaId,
) -> Value {
	build_struct_json_patch!(RuntimeGenesisConfig {
		balances: BalancesConfig {
			balances: endowed_accounts
				.iter()
				.cloned()
				.map(|k| (k, 1u128 << 60))
				.collect::<Vec<_>>(),
		},
		parachain_info: ParachainInfoConfig { parachain_id: id },
		collator_selection: CollatorSelectionConfig {
			invulnerables: invulnerables.iter().cloned().map(|(acc, _)| acc).collect::<Vec<_>>(),
			candidacy_bond: EXISTENTIAL_DEPOSIT * 16,
		},
		session: SessionConfig {
			keys: invulnerables
				.into_iter()
				.map(|(acc, aura)| {
					(
						acc.clone(),                 // account id
						acc,                         // validator id
						template_session_keys(aura), // session keys
					)
				})
				.collect::<Vec<_>>(),
		},
		polkadot_xcm: PolkadotXcmConfig { safe_xcm_version: Some(SAFE_XCM_VERSION) },
		sudo: SudoConfig { key: Some(root) },
	})
}

fn get_default_endowed_accounts() -> Vec<AccountId> {
	let mut accounts = Vec::new();
	
	// Add the sudo account first
	if let Ok(sudo_account) = AccountId::from_ss58check(SUDO_ACCOUNT) {
		accounts.push(sudo_account);
	}
	
	// Add the specified default accounts
	for account_str in DEFAULT_ENDOWED_ACCOUNTS {
		if let Ok(account) = AccountId::from_ss58check(account_str) {
			accounts.push(account);
		}
	}
	
	// Add well-known accounts for compatibility
	// accounts.extend(Sr25519Keyring::well_known().map(|k| k.to_account_id()));
	
	accounts
}

fn get_sudo_account() -> AccountId {
	AccountId::from_ss58check(SUDO_ACCOUNT)
		.expect("Valid sudo account address")
}

fn local_testnet_genesis() -> Value {
	testnet_genesis(
		// initial collators.
		vec![
			(Sr25519Keyring::Alice.to_account_id(), Sr25519Keyring::Alice.public().into()),
			(Sr25519Keyring::Bob.to_account_id(), Sr25519Keyring::Bob.public().into()),
		],
		get_default_endowed_accounts(),
		get_sudo_account(),
		PARACHAIN_ID.into(),
	)
}

fn development_config_genesis() -> Value {
	testnet_genesis(
		// initial collators.
		vec![
			(Sr25519Keyring::Alice.to_account_id(), Sr25519Keyring::Alice.public().into()),
			(Sr25519Keyring::Bob.to_account_id(), Sr25519Keyring::Bob.public().into()),
		],
		get_default_endowed_accounts(),
		get_sudo_account(),
		PARACHAIN_ID.into(),
	)
}

// TODO: Add treasury account initialization in genesis:
// 
// For production genesis config, add the treasury account with initial balance:
// 
// ```json
// "balances": {
//   "balances": [
//     ["5CiPPseXPECbkjWCa6MnjNokrgYjMqmKndv2rSnekmSK2DjL", 1000000000000], // 100 DOT
//     ["modlpy/trsry________________________________", 1000000000000] // Treasury: 100 DOT
//   ]
// }
// ```
// 
// The treasury account address is: 5CiPPseXPECbkjWCa6MnjNokrgYjMqmKndv2rSnekmSK2DjL
// Derived from: "modlpy/trsry" + padding

/// Provides the JSON representation of predefined genesis config for given `id`.
pub fn get_preset(id: &PresetId) -> Option<vec::Vec<u8>> {
	let patch = match id.as_ref() {
		sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET => local_testnet_genesis(),
		sp_genesis_builder::DEV_RUNTIME_PRESET => development_config_genesis(),
		_ => return None,
	};
	Some(
		serde_json::to_string(&patch)
			.expect("serialization to json is expected to work. qed.")
			.into_bytes(),
	)
}

/// List of supported presets.
pub fn preset_names() -> Vec<PresetId> {
	vec![
		PresetId::from(sp_genesis_builder::DEV_RUNTIME_PRESET),
		PresetId::from(sp_genesis_builder::LOCAL_TESTNET_RUNTIME_PRESET),
	]
}