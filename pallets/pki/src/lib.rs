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

//! # Public Key Infrastructure (PKI) Pallet
//!
//! A pallet for managing public keys required for exchange agreements and peer IDs with TTL support.
//!
//! ## Overview
//!
//! This pallet provides:
//! - Storage for exchange public keys mapped by AccountID
//! - Storage for peer IDs mapped by AccountID  
//! - Key rotation functionality through extrinsics
//! - TTL (Time To Live) storage for automatic key expiration
//!
//! ## Features
//!
//! - **Exchange Key Management**: Store and rotate public keys needed for exchange agreements
//! - **Peer ID Management**: Store and manage peer identifiers
//! - **Key Rotation**: Secure rotation of keys through signed extrinsics
//! - **TTL Support**: Automatic expiration of keys based on time-to-live values

#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

pub mod weights;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;

#[frame_support::pallet]
pub mod pallet {
	use frame_support::{
		dispatch::DispatchResult,
		pallet_prelude::*,
		traits::{Currency, ReservableCurrency, Get, StorageVersion},
	};
	use frame_system::pallet_prelude::*;
	use core::marker::PhantomData;
	use crate::weights::WeightInfo;

	/// Configure the pallet by specifying the parameters and types on which it depends.
	#[pallet::config]
	pub trait Config: frame_system::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

		/// A type representing the weights required by the dispatchables of this pallet.
		type WeightInfo: crate::weights::WeightInfo;

		/// The currency used for staking
		type Currency: Currency<Self::AccountId> + ReservableCurrency<Self::AccountId>;

		/// Default TTL duration in blocks
		#[pallet::constant]
		type DefaultTtl: Get<BlockNumberFor<Self>>;

		/// Anti-spam stake required to create a PKI profile
		#[pallet::constant]
		type MinimumStake: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

		/// Maximum number of accounts per cleanup batch
		#[pallet::constant]
		type MaxAccountsPerCleanup: Get<u32>;
	}

	const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

	#[pallet::pallet]
	#[pallet::storage_version(STORAGE_VERSION)]
	pub struct Pallet<T>(PhantomData<T>);

	/// PKI Profile data structure containing both keys and profile CID
	#[derive(
		Encode, Decode, MaxEncodedLen, TypeInfo, CloneNoBound, PartialEqNoBound, RuntimeDebug,
	)]
	#[scale_info(skip_type_params(T))]
	pub struct PkiProfile<T: Config> {
		/// Bob's exchange public key Sr25519/Ed25519 for secure communication (32 bytes)
		pub exchange_key: [u8; 32],
		/// The libp2p peer ID for network identification (38 bytes: multihash format)
		pub peer_id: [u8; 38],
		/// CID v1 (Content Identifier) containing the profile in binary format (36 bytes) - Optional
		pub profile_cid: Option<[u8; 36]>,
		/// Amount of currency staked for this profile
		pub staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		/// Block number when this profile was created
		pub created_at: BlockNumberFor<T>,
		/// Block number when this profile will expire (TTL)
		pub expires_at: BlockNumberFor<T>,
	}

	/// Storage for PKI profiles indexed by AccountID
	#[pallet::storage]
	#[pallet::getter(fn pki_profiles)]
	pub type PkiProfiles<T: Config> = StorageMap<
		Hasher = Blake2_128Concat, 
		Key = T::AccountId, 
		Value = PkiProfile<T>,
		QueryKind = OptionQuery,
	>;

	/// TTL cleanup tracking - maps block numbers to lists of accounts that need cleanup
	#[pallet::storage]
	#[pallet::getter(fn ttl_cleanup)]
	pub type TtlCleanup<T: Config> = StorageMap<
		Hasher = Blake2_128Concat,
		Key = BlockNumberFor<T>,
		Value = BoundedVec<T::AccountId, T::MaxAccountsPerCleanup>, // Increased limit for better scalability
		QueryKind = OptionQuery,
	>;

	/// Events emitted by this pallet
	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// PKI profile has been set or updated for an account
		ProfileStored { 
			account: T::AccountId, 
			staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
			expires_at: BlockNumberFor<T> 
		},
		/// Profile has been removed for an account
		ProfileRemoved { 
			account: T::AccountId,
			unstaked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		},
		/// Profile has been cleaned up due to TTL expiration
		ProfileCleanedUp { 
			account: T::AccountId,
			unstaked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		},

	}

	/// Errors that can be returned by this pallet
	#[pallet::error]
	pub enum Error<T> {
		/// Profile not found for this account
		ProfileNotFound,
		/// TTL value is too small (must be at least 1 block)
		TtlTooSmall,
		/// Cannot add more accounts to TTL cleanup list
		TtlCleanupListFull,
		/// Insufficient balance to stake the required amount
		InsufficientBalance,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
		fn on_initialize(block_number: BlockNumberFor<T>) -> Weight {
			// Clean up expired keys with dynamic weight calculation
			let accounts_count = TtlCleanup::<T>::get(block_number)
				.map(|accounts| accounts.len() as u64)
				.unwrap_or(0);
			
			Self::cleanup_expired_keys(block_number);
			
			// Weight: base cost + per account cleanup cost
			Weight::from_parts(10_000 + (accounts_count * 50_000), 0)
		}
	}

	/// Dispatchable functions for PKI profile management
	#[pallet::call]
	impl<T: Config> Pallet<T> {
		/// Set or update a complete PKI profile for the caller
		#[pallet::call_index(0)]
		#[pallet::weight(T::WeightInfo::set_profile())]
		pub fn set_profile(
			origin: OriginFor<T>,
			exchange_key: [u8; 32],
			peer_id: [u8; 38],
			profile_cid: Option<[u8; 36]>,
			ttl: Option<BlockNumberFor<T>>,
		) -> DispatchResultWithPostInfo {
			let who = ensure_signed(origin)?;

			let current_block = frame_system::Pallet::<T>::block_number();
			let stake_amount = T::MinimumStake::get();

			// Calculate expiration block
			let ttl_duration = ttl.unwrap_or(T::DefaultTtl::get());
			ensure!(ttl_duration > Zero::zero(), Error::<T>::TtlTooSmall);
			let expires_at = current_block + ttl_duration;

			// Check if updating existing profile or creating new one
			let is_update = PkiProfiles::<T>::contains_key(&who);
			
			if !is_update {
				// For new profiles, reserve the stake
				T::Currency::reserve(&who, stake_amount)
					.map_err(|_| Error::<T>::InsufficientBalance)?;
			} else {
				// For updates, remove old TTL cleanup entry (only this account)
				if let Some(existing_profile) = PkiProfiles::<T>::get(&who) {
					TtlCleanup::<T>::try_mutate(&existing_profile.expires_at, |maybe_accounts| {
						if let Some(accounts) = maybe_accounts {
							accounts.retain(|acc| acc != &who);
							if accounts.is_empty() {
								*maybe_accounts = None;
							}
						}
						Ok::<(), Error<T>>(())
					}).ok(); // Ignore errors - cleanup is best effort
				}
			}

			let profile = PkiProfile {
				exchange_key,
				peer_id,
				profile_cid,
				staked_amount: stake_amount,
				created_at: current_block,
				expires_at,
			};

			// Store the profile
			PkiProfiles::<T>::insert(&who, &profile);

			// Add to TTL cleanup schedule
			Self::schedule_ttl_cleanup(&who, expires_at)?;

			// Emit event
			Self::deposit_event(Event::ProfileStored { 
				account: who, 
				staked_amount: stake_amount,
				expires_at 
			});

			Ok(().into())
		}

		/// Remove the PKI profile for the caller and unreserve staked funds
		#[pallet::call_index(1)]
		#[pallet::weight(T::WeightInfo::remove_profile())]
		pub fn remove_profile(origin: OriginFor<T>) -> DispatchResultWithPostInfo {
			let who = ensure_signed(origin)?;

			// Check if profile exists
			let profile = PkiProfiles::<T>::get(&who).ok_or(Error::<T>::ProfileNotFound)?;

			

			// Unreserve staked funds
			T::Currency::unreserve(&who, profile.staked_amount);

			// Remove from storage
			PkiProfiles::<T>::remove(&who);

			// Remove from TTL cleanup schedule (legacy cleanup)
			TtlCleanup::<T>::try_mutate(&profile.expires_at, |maybe_accounts| {
				if let Some(accounts) = maybe_accounts {
					accounts.retain(|acc| acc != &who);
					if accounts.is_empty() {
						*maybe_accounts = None;
					}
				}
				Ok::<(), Error<T>>(())
			}).ok(); // Ignore errors - cleanup is best effort

			// Emit event
			Self::deposit_event(Event::ProfileRemoved { 
				account: who, 
				unstaked_amount: profile.staked_amount 
			});

			Ok(().into())
		}
	}

	impl<T: Config> Pallet<T> {


		/// Schedule an account for TTL cleanup (legacy method)
		fn schedule_ttl_cleanup(
			account: &T::AccountId,
			expires_at: BlockNumberFor<T>,
		) -> DispatchResult {
			TtlCleanup::<T>::try_mutate(expires_at, |maybe_accounts| {
				let accounts = maybe_accounts.get_or_insert_with(|| BoundedVec::new());
				accounts.try_push(account.clone())
					.map_err(|_| Error::<T>::TtlCleanupListFull)?;
				Ok::<(), Error<T>>(())
			})?;
			Ok(())
		}

		/// Clean up expired profiles for the given block number (legacy method)
		fn cleanup_expired_keys(block_number: BlockNumberFor<T>) {
			if let Some(accounts) = TtlCleanup::<T>::take(block_number) {
				for account in accounts.iter() {
					// Check and clean expired profile
					if let Some(profile) = PkiProfiles::<T>::get(account) {
						if profile.expires_at <= block_number {
							// ✅ CRITICAL FIX: Unreserve staked funds
							T::Currency::unreserve(&account, profile.staked_amount);
							
							PkiProfiles::<T>::remove(account);
							Self::deposit_event(Event::ProfileCleanedUp {
								account: account.clone(),
								unstaked_amount: profile.staked_amount,
							});
						}
					}
				}
			}
		}

		/// Get PKI profile for an account (public function)
		pub fn get_profile(account: &T::AccountId) -> Option<PkiProfile<T>> {
			PkiProfiles::<T>::get(account)
		}

		/// Get exchange key for an account (public function)
		pub fn get_exchange_key(account: &T::AccountId) -> Option<[u8; 32]> {
			PkiProfiles::<T>::get(account).map(|profile| profile.exchange_key)
		}

		/// Get peer ID for an account (public function)
		pub fn get_peer_id(account: &T::AccountId) -> Option<[u8; 38]> {
			PkiProfiles::<T>::get(account).map(|profile| profile.peer_id)
		}

		/// Get profile CID for an account (public function)
		pub fn get_profile_cid(account: &T::AccountId) -> Option<[u8; 36]> {
			PkiProfiles::<T>::get(account).and_then(|profile| profile.profile_cid)
		}

		/// Check if an account has a valid (non-expired) profile
		pub fn has_valid_profile(account: &T::AccountId) -> bool {
			if let Some(profile) = PkiProfiles::<T>::get(account) {
				let current_block = frame_system::Pallet::<T>::block_number();
				profile.expires_at > current_block
			} else {
				false
			}
		}

		/// Check if an account has valid (non-expired) exchange key
		pub fn has_valid_exchange_key(account: &T::AccountId) -> bool {
			Self::has_valid_profile(account)
		}

		/// Check if an account has valid (non-expired) peer ID
		pub fn has_valid_peer_id(account: &T::AccountId) -> bool {
			Self::has_valid_profile(account)
		}
	}
} 