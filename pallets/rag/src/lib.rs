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

//! # RAG Pallet
//!
//! A pallet for managing RAG (Retrieval-Augmented Generation) metadata indexed by CID v1.
//!
//! ## Overview
//!
//! This pallet provides:
//! - Storage for RAG metadata mapped by CID v1
//! - Metadata containing name, description, tags, and publisher info
//! - TTL (Time To Live) support for automatic cleanup
//! - Efficient storage with fixed-size arrays where possible
//!
//! ## Features
//!
//! - **Metadata Management**: Store and manage RAG metadata
//! - **CID v1 Indexing**: Use Content Identifiers as primary keys
//! - **Publisher Tracking**: Track who published each metadata entry
//! - **Tag System**: Support for categorization with tags
//! - **TTL Support**: Automatic expiration and cleanup of entries

#![cfg_attr(not(feature = "std"), no_std)]
extern crate alloc;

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
		sp_runtime::traits::Saturating,
	};
	use frame_system::pallet_prelude::*;
	use sp_io::hashing::blake2_256;
	use core::marker::PhantomData;
	use alloc::vec::Vec;

	use crate::weights::WeightInfo;

	/// Configure the pallet by specifying the parameters and types on which it depends.
	#[pallet::config]
	pub trait Config: frame_system::Config {
		type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

		/// A type representing the weights required by the dispatchables of this pallet.
		type WeightInfo: crate::weights::WeightInfo;

		/// The currency used for staking RAG metadata
		type Currency: Currency<Self::AccountId> + ReservableCurrency<Self::AccountId>;

		/// Minimum stake required to publish RAG metadata
		#[pallet::constant]
		type MinimumStake: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

		/// Treasury account where slashed funds are sent
		#[pallet::constant]
		type TreasuryAccount: Get<Self::AccountId>;

		/// Default TTL duration in blocks
		#[pallet::constant]
		type DefaultTtl: Get<BlockNumberFor<Self>>;

		/// Extension period for metadata TTL (6 months)
		#[pallet::constant]
		type ExtensionPeriod: Get<BlockNumberFor<Self>>;
	}

	const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

	#[pallet::pallet]
	#[pallet::storage_version(STORAGE_VERSION)]
	pub struct Pallet<T>(PhantomData<T>);

	/// RAG metadata structure containing all required information
	#[derive(
		Encode, Decode, MaxEncodedLen, TypeInfo, CloneNoBound, PartialEqNoBound, RuntimeDebug,
	)]
	#[scale_info(skip_type_params(T))]
	pub struct RagMetadata<T: Config> {
		/// CID v1 for instruction content (36 bytes)
		pub instruction_cid: [u8; 36],
		/// CID v1 for resource content (36 bytes)
		pub resource_cid: [u8; 36],
		/// CID v1 for schema definition (36 bytes)
		pub schema_cid: [u8; 36],
		/// List of RAG metadata hashes representing workflow steps (up to 64 entries, 36 bytes each)
		pub steps: BoundedVec<[u8; 32], ConstU32<64>>,
		/// Block number when this metadata was created
		pub created_at: BlockNumberFor<T>,
		/// Block number when this metadata will expire (TTL)
		pub expires_at: BlockNumberFor<T>,
		/// Amount staked for this metadata entry
		pub staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		/// Account ID of the publisher who created this entry
		pub publisher: T::AccountId,
		/// Name of the RAG entry (max 50 characters)
		pub name: BoundedVec<u8, ConstU32<50>>,
		/// Description of the RAG entry (max 300 characters)
		pub description: BoundedVec<u8, ConstU32<300>>,
		/// List of tags for categorization (up to 10 tags, 15 chars each)
		pub tags: BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>>,
	}

	/// Storage for RAG metadata indexed by hash of (instruction_cid, resource_cid, schema_cid)
	#[pallet::storage]
	#[pallet::getter(fn rag_metadata)]
	pub type RagStorage<T: Config> = StorageMap<
		Hasher = Blake2_128Concat, 
		Key = [u8; 32], // Blake2-256 hash of the 3 CIDs
		Value = RagMetadata<T>,
		QueryKind = OptionQuery,
	>;

	/// TTL cleanup tracking - maps block numbers to lists of metadata hashes that need cleanup
	#[pallet::storage]
	#[pallet::getter(fn ttl_cleanup)]
	pub type TtlCleanup<T: Config> = StorageMap<
		Hasher = Blake2_128Concat,
		Key = BlockNumberFor<T>,
		Value = BoundedVec<[u8; 32], ConstU32<1000>>, // Up to 1000 metadata hashes per block cleanup
		QueryKind = OptionQuery,
	>;

	/// Events emitted by this pallet
	#[pallet::event]
	#[pallet::generate_deposit(pub(super) fn deposit_event)]
	pub enum Event<T: Config> {
		/// RAG metadata has been stored
		MetadataStored {
			metadata_hash: [u8; 32],
			instruction_cid: [u8; 36],
			resource_cid: [u8; 36],
			schema_cid: [u8; 36],
			publisher: T::AccountId,
			staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
			expires_at: BlockNumberFor<T>,
		},
		/// RAG metadata has been removed
		MetadataRemoved {
			metadata_hash: [u8; 32],
			publisher: T::AccountId,
			unstaked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		},
		/// RAG metadata has been cleaned up due to TTL expiration
		MetadataCleanedUp {
			metadata_hash: [u8; 32],
			unstaked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		},
		/// RAG metadata has been slashed by sudo
		MetadataSlashed {
			metadata_hash: [u8; 32],
			publisher: T::AccountId,
			slashed_amount: <T::Currency as Currency<T::AccountId>>::Balance,
		},
		/// RAG metadata TTL has been extended with additional stake
		MetadataExtended {
			metadata_hash: [u8; 32],
			new_expires_at: BlockNumberFor<T>,
			additional_stake: <T::Currency as Currency<T::AccountId>>::Balance,
		},
	}

	/// Errors that can be returned by this pallet
	#[pallet::error]
	pub enum Error<T> {
		/// Metadata not found for this CID
		MetadataNotFound,
		/// TTL value is too small (must be at least 1 block)
		TtlTooSmall,
		/// Cannot add more CIDs to TTL cleanup list
		TtlCleanupListFull,
		/// Metadata already exists for this CID
		MetadataAlreadyExists,
		/// Name contains invalid characters or is too long
		InvalidName,
		/// Description contains invalid characters or is too long
		InvalidDescription,
		/// Tag contains invalid characters or is too long
		InvalidTag,
		/// Insufficient balance to stake for metadata publication
		InsufficientBalance,
		/// Only the publisher can perform this action
		NotPublisher,
		/// TTL would cause block number overflow
		TtlTooLarge,
	}

	#[pallet::hooks]
	impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
		fn on_initialize(block_number: BlockNumberFor<T>) -> Weight {
			// Clean up expired metadata with dynamic weight calculation
			let hashes_count = TtlCleanup::<T>::get(block_number)
				.map(|hashes| hashes.len() as u64)
				.unwrap_or(0);
			
			Self::cleanup_expired_metadata(block_number);
			
			// Weight: base cost + per metadata cleanup cost
			// Cleanup involves: RagStorage read/remove + TtlCleanup cleanup + event
			// Based on remove_metadata benchmark: ~33.5µs per item
			Weight::from_parts(10_000 + (hashes_count * 35_000), 0)
		}
	}

	/// Dispatchable functions for RAG metadata management
	#[pallet::call]
	impl<T: Config> Pallet<T> {
		/// Store RAG metadata with instruction, resource, and schema CIDs
		#[pallet::call_index(0)]
		#[pallet::weight(T::WeightInfo::store_metadata())]
		pub fn store_metadata(
			origin: OriginFor<T>,
			instruction_cid: [u8; 36],
			resource_cid: [u8; 36],
			schema_cid: [u8; 36],
			steps: BoundedVec<[u8; 32], ConstU32<64>>,
			name: BoundedVec<u8, ConstU32<50>>,
			description: BoundedVec<u8, ConstU32<300>>,
			tags: BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>>,
			ttl: Option<BlockNumberFor<T>>,
		) -> DispatchResultWithPostInfo {
					let who = ensure_signed(origin)?;

		let current_block = frame_system::Pallet::<T>::block_number();

		// Calculate metadata hash from the 3 CIDs and steps
		let metadata_hash = Self::calculate_metadata_hash(&instruction_cid, &resource_cid, &schema_cid, &steps);

		// Calculate expiration block
		let ttl_duration = ttl.unwrap_or(T::DefaultTtl::get());
		ensure!(ttl_duration > Zero::zero(), Error::<T>::TtlTooSmall);
		let expires_at = current_block
			.checked_add(&ttl_duration)
			.ok_or(Error::<T>::TtlTooLarge)?;

		// Check if metadata with this hash already exists
		ensure!(
			!RagStorage::<T>::contains_key(&metadata_hash),
			Error::<T>::MetadataAlreadyExists
		);

		// Validate inputs
		Self::validate_name(&name)?;
		Self::validate_description(&description)?;
		for tag in &tags {
			Self::validate_tag(tag)?;
		}

		// Reserve minimum stake
		let stake_amount = T::MinimumStake::get();
		T::Currency::reserve(&who, stake_amount)
			.map_err(|_| Error::<T>::InsufficientBalance)?;

		// Clone who only once for both metadata and event
		let publisher = who.clone();

		let metadata = RagMetadata {
			instruction_cid,
			resource_cid,
			schema_cid,
			steps,
			created_at: current_block,
			expires_at,
			staked_amount: stake_amount,
			publisher: publisher.clone(),
			name,
			description,
			tags,
		};

		// Store the metadata using the calculated hash as key
		RagStorage::<T>::insert(&metadata_hash, &metadata);

		// Add metadata hash to TTL cleanup schedule
		Self::schedule_ttl_cleanup(&metadata_hash, expires_at)?;

		// Emit event
		Self::deposit_event(Event::MetadataStored {
			metadata_hash,
			instruction_cid,
			resource_cid,
			schema_cid,
			publisher,
			staked_amount: stake_amount,
			expires_at,
		});

			Ok(().into())
		}

		/// Remove RAG metadata by metadata hash
		#[pallet::call_index(1)]
		#[pallet::weight(T::WeightInfo::remove_metadata())]
		pub fn remove_metadata(
			origin: OriginFor<T>,
			metadata_hash: [u8; 32],
		) -> DispatchResultWithPostInfo {
			let who = ensure_signed(origin)?;

					// Check if metadata exists
		let metadata = RagStorage::<T>::get(&metadata_hash).ok_or(Error::<T>::MetadataNotFound)?;

			// Only publisher can remove their metadata
			ensure!(metadata.publisher == who, Error::<T>::NotPublisher);

							// Unreserve staked funds
		T::Currency::unreserve(&metadata.publisher, metadata.staked_amount);

		// Remove from storage
		RagStorage::<T>::remove(&metadata_hash);

		// Remove from TTL cleanup schedule
		TtlCleanup::<T>::try_mutate(&metadata.expires_at, |maybe_hashes| {
			if let Some(hashes) = maybe_hashes {
				hashes.retain(|h| h != &metadata_hash);
				if hashes.is_empty() {
					*maybe_hashes = None;
				}
			}
			Ok::<(), Error<T>>(())
		}).ok(); // Ignore errors - cleanup is best effort

		// Emit event
		Self::deposit_event(Event::MetadataRemoved {
			metadata_hash,
			publisher: who,
			unstaked_amount: metadata.staked_amount,
		});

		Ok(().into())
	}

		/// Extend RAG metadata TTL by 6 months (requires additional stake equal to initial)
		/// 
		/// **Anyone** can extend metadata by staking the required amount.
		/// Upon expiration, **all stake** (initial + extensions) is returned to the **original publisher**.
		/// This allows third parties (services, DAOs, interested parties) to keep workflows alive.
		#[pallet::call_index(3)]
		#[pallet::weight(T::WeightInfo::extend_metadata())]
		pub fn extend_metadata(
			origin: OriginFor<T>,
			metadata_hash: [u8; 32],
		) -> DispatchResultWithPostInfo {
			let who = ensure_signed(origin)?;

			// Check if metadata exists
			let mut metadata = RagStorage::<T>::get(&metadata_hash).ok_or(Error::<T>::MetadataNotFound)?;

			// Calculate extension stake (100% of initial stake for chain-favorable economics)
			// 3.0 RAG initial (180j) → 3.0 RAG extension (180j) → 6.0 RAG total (360j)
			// Ratio maintained: 6.0 / 360 = 0.0167 RAG/jour (constant, favorable to chain)
			let extension_stake = T::MinimumStake::get();
			
			// Reserve additional stake
			T::Currency::reserve(&who, extension_stake)
				.map_err(|_| Error::<T>::InsufficientBalance)?;
			
			// Update staked amount
			metadata.staked_amount = metadata.staked_amount.saturating_add(extension_stake);

			// Remove old TTL cleanup entry
			TtlCleanup::<T>::try_mutate(&metadata.expires_at, |maybe_hashes| {
				if let Some(hashes) = maybe_hashes {
					hashes.retain(|h| h != &metadata_hash);
					if hashes.is_empty() {
						*maybe_hashes = None;
					}
				}
				Ok::<(), Error<T>>(())
			}).ok(); // Ignore errors - cleanup is best effort

			// Extend the TTL by extension period
			let new_expires_at = metadata.expires_at
				.checked_add(&T::ExtensionPeriod::get())
				.ok_or(Error::<T>::TtlTooLarge)?;
			metadata.expires_at = new_expires_at;

			// Update the metadata in storage
			RagStorage::<T>::insert(&metadata_hash, &metadata);

			// Schedule new TTL cleanup
			Self::schedule_ttl_cleanup(&metadata_hash, new_expires_at)?;

			// Emit event with additional stake info
			Self::deposit_event(Event::MetadataExtended {
				metadata_hash,
				new_expires_at,
				additional_stake: extension_stake,
			});

			Ok(().into())
		}

			/// Slash RAG metadata (sudo only)
	#[pallet::call_index(2)]
	#[pallet::weight(T::WeightInfo::slash_metadata())]
	pub fn slash_metadata(
		origin: OriginFor<T>,
		metadata_hash: [u8; 32],
	) -> DispatchResultWithPostInfo {
		ensure_root(origin)?;

		// Check if metadata exists
		let metadata = RagStorage::<T>::get(&metadata_hash).ok_or(Error::<T>::MetadataNotFound)?;

		// Transfer slashed funds from reserved balance to treasury
		let slashed_amount = metadata.staked_amount;
		let treasury_account = T::TreasuryAccount::get();
		
		// Slash reserved funds directly to treasury using repatriate_reserved
		// This is safer and atomic, avoiding issues with unreserve + transfer
		let _remaining = T::Currency::repatriate_reserved(
			&metadata.publisher,
			&treasury_account,
			slashed_amount,
			frame_support::traits::BalanceStatus::Free,
		)?;

		// Remove from storage
		RagStorage::<T>::remove(&metadata_hash);

		// Remove from TTL cleanup schedule
		TtlCleanup::<T>::try_mutate(&metadata.expires_at, |maybe_hashes| {
			if let Some(hashes) = maybe_hashes {
				hashes.retain(|h| h != &metadata_hash);
				if hashes.is_empty() {
					*maybe_hashes = None;
				}
			}
			Ok::<(), Error<T>>(())
		}).ok(); // Ignore errors - cleanup is best effort

		// Emit event
		Self::deposit_event(Event::MetadataSlashed {
			metadata_hash,
			publisher: metadata.publisher,
			slashed_amount,
		});

		Ok(().into())
	}
}

	impl<T: Config> Pallet<T> {
		/// Calculate metadata hash from instruction, resource, and schema CIDs
		pub fn calculate_metadata_hash(
			instruction_cid: &[u8; 36],
			resource_cid: &[u8; 36],
			schema_cid: &[u8; 36],
			steps: &BoundedVec<[u8; 32], ConstU32<64>>,
		) -> [u8; 32] {
			// Use fixed-size array instead of Vec for deterministic memory usage
			let mut input = [0u8; 140]; // 36 * 3 + 32 = 140 bytes
			input[0..36].copy_from_slice(instruction_cid);
			input[36..72].copy_from_slice(resource_cid);
			input[72..108].copy_from_slice(schema_cid);
			// Calculate the hash of the steps (32 bytes)
			let steps_hash = blake2_256(&steps.encode());
			input[108..140].copy_from_slice(&steps_hash);
			
			blake2_256(&input)
		}

		/// Schedule a metadata hash for TTL cleanup
		fn schedule_ttl_cleanup(
			metadata_hash: &[u8; 32],
			expires_at: BlockNumberFor<T>,
		) -> DispatchResult {
			TtlCleanup::<T>::try_mutate(expires_at, |maybe_hashes| {
				let hashes = maybe_hashes.get_or_insert_with(|| BoundedVec::new());
				hashes.try_push(*metadata_hash)
					.map_err(|_| Error::<T>::TtlCleanupListFull)?;
				Ok::<(), Error<T>>(())
			})?;
			Ok(())
		}

		/// Clean up expired metadata for the given block number
		fn cleanup_expired_metadata(block_number: BlockNumberFor<T>) {
			if let Some(hashes) = TtlCleanup::<T>::take(block_number) {
							for metadata_hash in hashes.iter() {
				// Check and clean expired metadata
				if let Some(metadata) = RagStorage::<T>::get(metadata_hash) {
					if metadata.expires_at <= block_number {
						// Unreserve staked funds
						T::Currency::unreserve(&metadata.publisher, metadata.staked_amount);
						
						RagStorage::<T>::remove(metadata_hash);
						Self::deposit_event(Event::MetadataCleanedUp {
							metadata_hash: *metadata_hash,
							unstaked_amount: metadata.staked_amount,
						});
					}
				}
			}
			}
		}

		/// Validate name field
		fn validate_name(name: &BoundedVec<u8, ConstU32<50>>) -> DispatchResult {
			// Check if name is not empty and contains valid UTF-8
			ensure!(!name.is_empty(), Error::<T>::InvalidName);
			ensure!(
				core::str::from_utf8(name).is_ok(),
				Error::<T>::InvalidName
			);
			Ok(())
		}

		/// Validate description field
		fn validate_description(description: &BoundedVec<u8, ConstU32<300>>) -> DispatchResult {
			// Description can be empty, but if not empty must be valid UTF-8
			if !description.is_empty() {
				ensure!(
					core::str::from_utf8(description).is_ok(),
					Error::<T>::InvalidDescription
				);
			}
			Ok(())
		}

		/// Validate tag field
		fn validate_tag(tag: &BoundedVec<u8, ConstU32<15>>) -> DispatchResult {
			// Check if tag is not empty and contains valid UTF-8
			ensure!(!tag.is_empty(), Error::<T>::InvalidTag);
			ensure!(
				core::str::from_utf8(tag).is_ok(),
				Error::<T>::InvalidTag
			);
			Ok(())
		}

		/// Get RAG metadata by hash (public function)
		pub fn get_metadata(metadata_hash: &[u8; 32]) -> Option<RagMetadata<T>> {
			RagStorage::<T>::get(metadata_hash)
		}

		/// Find RAG metadata by multiple tags with AND logic
		/// Returns up to 10 results that contain ALL of the specified tags
		/// 
		/// **IMPORTANT**: This function iterates over storage and is expensive!
		/// - Scans maximum 1000 entries to prevent DoS attacks
		/// - Returns up to 10 results
		/// - Consider using off-chain RPC for large-scale searches
		/// 
		/// # Arguments
		/// * `required_tags` - A bounded vector of up to 10 tags that must all be present
		/// 
		/// # Returns
		/// A vector of tuples containing (metadata_hash, rag_metadata) for matching entries
		/// Limited to 10 results and stops iteration early when 10 matches are found
		pub fn find_by_all_tags(
			required_tags: &BoundedVec<BoundedVec<u8, ConstU32<15>>, ConstU32<10>>
		) -> Vec<([u8; 32], RagMetadata<T>)> {
			if required_tags.is_empty() {
				return Vec::new();
			}

			// Protection DoS: scan max 1000 items total
			RagStorage::<T>::iter()
				.take(1000) // Limit total iteration to prevent DoS
				.filter(|(_, metadata)| {
					// Check if ALL required tags are present in the metadata tags
					required_tags.iter().all(|required_tag| {
						metadata.tags.iter().any(|tag| tag == required_tag)
					})
				})
				.take(10) // Return max 10 results
				.collect()
		}
		
	}
} 