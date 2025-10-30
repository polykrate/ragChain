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

#![cfg_attr(not(feature = "std"), no_std)]

//! # Crypto Trail Pallet
//!
//! A pallet for storing cryptographic trails with encrypted CIDs, ephemeral keys,
//! nonces, content hashes, and Substrate account signatures.

pub use pallet::*;

pub mod weights;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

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
	use core::marker::PhantomData;
	use crate::weights::WeightInfo;
	#[cfg(not(feature = "runtime-benchmarks"))]
	use sp_core::{sr25519, crypto::Pair as CryptoPair};

    const STORAGE_VERSION: StorageVersion = StorageVersion::new(0);

    #[pallet::pallet]
    #[pallet::storage_version(STORAGE_VERSION)]
    pub struct Pallet<T>(PhantomData<T>);

    /// Configuration trait for the crypto trail pallet
    #[pallet::config]
    pub trait Config: frame_system::Config {
        /// The overarching runtime event type.
        type RuntimeEvent: From<Event<Self>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;

        /// Weight information for extrinsics in this pallet.
        type WeightInfo: crate::weights::WeightInfo;

        /// The currency used for staking crypto trails
        type Currency: Currency<Self::AccountId> + ReservableCurrency<Self::AccountId>;

        /// Minimum stake required to store a crypto trail
        #[pallet::constant]
        type MinimumStake: Get<<Self::Currency as Currency<Self::AccountId>>::Balance>;

        /// Default TTL for crypto trails (1 month)
        #[pallet::constant]
        type DefaultTtl: Get<BlockNumberFor<Self>>;

        /// Extension period for trails (6 months)
        #[pallet::constant]
        type ExtensionPeriod: Get<BlockNumberFor<Self>>;


    }

    /// The CryptoTrail structure containing all cryptographic data
    #[derive(Clone, PartialEq, Eq, Debug, Encode, Decode, TypeInfo, MaxEncodedLen)]
    #[scale_info(skip_type_params(T))]
    pub struct CryptoTrail<T: Config> {
        /// Account ID of the creator who stored this trail
        pub creator: T::AccountId,
        /// Encrypted CID v1 with ChaCha20-Poly1305 (36 + 16 = 52 bytes)
        pub encrypted_cid: [u8; 52],
        /// Alice's ephemeral public key Sr25519/Ed25519 (32 bytes)
        pub ephemeral_pubkey: [u8; 32],
        /// Nonce for CID encryption with ChaCha20-Poly1305 (12 bytes)
        pub cid_nonce: [u8; 12],
        /// Nonce for content encryption with ChaCha20-Poly1305 (12 bytes)
        pub content_nonce: [u8; 12],
        /// Hash32 for content (32 bytes)
        pub content_hash: [u8; 32],
        /// Electronic signature from Substrate account (Sr25519/Ed25519 - 64 bytes)
        pub substrate_signature: [u8; 64],
        /// Amount staked for this trail entry
        pub staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
        /// Block number when the trail was created
        pub created_at: BlockNumberFor<T>,
        /// Block number when the trail expires
        pub expires_at: BlockNumberFor<T>,
    }

    /// Storage map for crypto trails indexed by content hash
    #[pallet::storage]
    #[pallet::getter(fn crypto_trails)]
    pub type CryptoTrails<T: Config> = StorageMap<
        Hasher = Blake2_128Concat,
        Key = [u8; 32], // content_hash as key
        Value = CryptoTrail<T>,
        QueryKind = OptionQuery,
    >;

    /// Storage map for TTL cleanup, maps block numbers to content hashes that expire at that block
    #[pallet::storage]
    #[pallet::getter(fn ttl_cleanup)]
    pub type TtlCleanup<T: Config> = StorageMap<
        Hasher = Blake2_128Concat,
        Key = BlockNumberFor<T>,
        Value = BoundedVec<[u8; 32], ConstU32<1000>>, // content_hashes instead of AccountIds
        QueryKind = OptionQuery,
    >;

    /// Events emitted by the crypto trail pallet
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// A crypto trail was stored successfully
        TrailStored {
            creator: T::AccountId,
            content_hash: [u8; 32],
            encrypted_cid: [u8; 52],
            ephemeral_pubkey: [u8; 32],
            cid_nonce: [u8; 12],
            content_nonce: [u8; 12],
            substrate_signature: [u8; 64],
            staked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
            expires_at: BlockNumberFor<T>,
        },
        /// A crypto trail was extended with additional stake
        TrailExtended {
            content_hash: [u8; 32],
            new_expires_at: BlockNumberFor<T>,
            additional_stake: <T::Currency as Currency<T::AccountId>>::Balance,
        },
        /// A crypto trail was automatically cleaned up due to expiration
        TrailCleanedUp {
            content_hash: [u8; 32],
            unstaked_amount: <T::Currency as Currency<T::AccountId>>::Balance,
        },
    }

            /// Errors that can occur in the crypto trail pallet
        #[pallet::error]
        	pub enum Error<T> {
            /// The crypto trail was not found for this content hash
            TrailNotFound,
            /// Invalid nonce provided
            InvalidNonce,
            /// Invalid signature provided
            InvalidSignature,
            /// TTL cleanup list is full for this block
            TtlCleanupListFull,
            /// Trail already exists for this content hash
            TrailAlreadyExists,
            /// Insufficient balance to stake for trail storage
            InsufficientBalance,
            /// TTL would overflow
            TtlOverflow,
        }

    /// Dispatchable functions for crypto trail management
    #[pallet::call]
    impl<T: Config> Pallet<T> {
        /// Store a new crypto trail for the caller (TTL: 1 month)
        #[pallet::call_index(0)]
        #[pallet::weight(T::WeightInfo::store_trail())]
        pub fn store_trail(
            origin: OriginFor<T>,
            encrypted_cid: [u8; 52],
            ephemeral_pubkey: [u8; 32],
            cid_nonce: [u8; 12],
            content_nonce: [u8; 12],
            content_hash: [u8; 32],
            substrate_signature: [u8; 64],
        ) -> DispatchResultWithPostInfo {
            let who = ensure_signed(origin)?;
            let current_block = frame_system::Pallet::<T>::block_number();
            let expires_at = current_block + T::DefaultTtl::get();

            // Verify that substrate_signature is a valid signature of content_hash by who
            // Skip signature verification in benchmarks (crypto ops are benchmarked separately)
            #[cfg(not(feature = "runtime-benchmarks"))]
            {
                // Convert AccountId to raw 32 bytes
                // For AccountId32, encode() returns the raw 32 bytes (no SCALE length prefix for fixed-size types)
                let who_encoded = who.encode();
                let who_bytes: [u8; 32] = who_encoded.as_slice().try_into()
                    .map_err(|_| Error::<T>::InvalidSignature)?;
                let public_key = sr25519::Public::from_raw(who_bytes);
                let signature = sr25519::Signature::from_raw(substrate_signature);
                
                // Reconstruct the wrapped message that was signed by the extension/MCP
                // The extension's signRaw() wraps as: b"<Bytes>" + content_hash + b"</Bytes>"
                let wrapped_message = [b"<Bytes>".as_ref(), &content_hash[..], b"</Bytes>".as_ref()].concat();
                
                ensure!(
                    sr25519::Pair::verify(&signature, &wrapped_message, &public_key),
                    Error::<T>::InvalidSignature
                );
            }

            // Check if trail already exists - prevent modification
            ensure!(
                !CryptoTrails::<T>::contains_key(&content_hash),
                Error::<T>::TrailAlreadyExists
            );

            // Reserve minimum stake for anti-spam
            let stake_amount = T::MinimumStake::get();
            T::Currency::reserve(&who, stake_amount)
                .map_err(|_| Error::<T>::InsufficientBalance)?;

            // Create the crypto trail structure
            let trail = CryptoTrail {
                creator: who.clone(),
                encrypted_cid,
                ephemeral_pubkey,
                cid_nonce,
                content_nonce,
                content_hash,
                substrate_signature,
                staked_amount: stake_amount,
                created_at: current_block,
                expires_at,
            };

            // Store the trail using content_hash as key
            CryptoTrails::<T>::insert(&content_hash, &trail);

            // Schedule TTL cleanup
            Self::schedule_ttl_cleanup(&content_hash, expires_at)?;

            // Emit event
            Self::deposit_event(Event::TrailStored {
                creator: who,
                content_hash,
                encrypted_cid,
                ephemeral_pubkey,
                cid_nonce,
                content_nonce,
                substrate_signature,
                staked_amount: stake_amount,
                expires_at,
            });

            Ok(().into())
        }

        /// Extend the crypto trail TTL by 6 months (requires additional stake)
        /// 
        /// **Anyone** can extend a trail by staking the required amount.
        /// Upon expiration, **all stake** (initial + extensions) is returned to the **original creator**.
        /// This allows third parties (services, DAOs, interested parties) to keep trails alive.
        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::extend_trail())]
        pub fn extend_trail(
            origin: OriginFor<T>,
            content_hash: [u8; 32],
        ) -> DispatchResultWithPostInfo {
            let who = ensure_signed(origin)?;

            // Get existing trail
            let mut trail = CryptoTrails::<T>::get(&content_hash).ok_or(Error::<T>::TrailNotFound)?;

            // Calculate extension stake (100% of initial stake for favorable chain economics)
            // Storage cost is proportional to DURATION, not percentage
            // 0.15 RAG initial (120j) + 0.15 RAG extension (120j) = 0.30 RAG total (240j)
            // Ratio maintained: 0.30 / 240 = 0.00125 RAG/jour (constant, favorable to chain)
            let extension_stake = T::MinimumStake::get();
            
            // Reserve additional stake
            T::Currency::reserve(&who, extension_stake)
                .map_err(|_| Error::<T>::InsufficientBalance)?;
            
            // Update staked amount
            trail.staked_amount = trail.staked_amount.saturating_add(extension_stake);

            // Remove old TTL cleanup entry
            TtlCleanup::<T>::try_mutate(&trail.expires_at, |maybe_hashes| {
                if let Some(hashes) = maybe_hashes {
                    hashes.retain(|hash| hash != &content_hash);
                    if hashes.is_empty() {
                        *maybe_hashes = None;
                    }
                }
                Ok::<(), Error<T>>(())
            }).ok();

            // Extend the TTL by extension period
            let new_expires_at = trail.expires_at
                .checked_add(&T::ExtensionPeriod::get())
                .ok_or(Error::<T>::TtlOverflow)?;
            trail.expires_at = new_expires_at;

            // Update the trail in storage
            CryptoTrails::<T>::insert(&content_hash, &trail);

            // Schedule new TTL cleanup
            Self::schedule_ttl_cleanup(&content_hash, new_expires_at)?;

            // Emit event with additional stake info
            Self::deposit_event(Event::TrailExtended {
                content_hash,
                new_expires_at,
                additional_stake: extension_stake,
            });

            Ok(().into())
        }

        /// Ping a crypto trail and return its data via event
        #[pallet::call_index(2)]
        #[pallet::weight(T::WeightInfo::ping_trail())]
        pub fn ping_trail(
            origin: OriginFor<T>,
            content_hash: [u8; 32],
        ) -> DispatchResultWithPostInfo {
            let _who = ensure_signed(origin)?;

            // Get existing trail
            let trail = CryptoTrails::<T>::get(&content_hash).ok_or(Error::<T>::TrailNotFound)?;

            // Emit event with all trail data
            Self::deposit_event(Event::TrailStored {
                creator: trail.creator,
                content_hash: trail.content_hash,
                encrypted_cid: trail.encrypted_cid,
                ephemeral_pubkey: trail.ephemeral_pubkey,
                cid_nonce: trail.cid_nonce,
                content_nonce: trail.content_nonce,
                substrate_signature: trail.substrate_signature,
                staked_amount: trail.staked_amount,
                expires_at: trail.expires_at,
            });

            Ok(().into())
        }
    }

    /// Hooks for automatic trail cleanup
    #[pallet::hooks]
    impl<T: Config> Hooks<BlockNumberFor<T>> for Pallet<T> {
        fn on_initialize(block_number: BlockNumberFor<T>) -> Weight {
            // Clean up expired trails with dynamic weight calculation
            let hashes_count = TtlCleanup::<T>::get(block_number)
                .map(|hashes| hashes.len() as u64)
                .unwrap_or(0);
            
            Self::cleanup_expired_trails(block_number);
            
            // Weight: base cost + per hash cleanup cost
            Weight::from_parts(10_000 + (hashes_count * 30_000), 0)
        }
    }

    /// Public functions for querying crypto trails
    impl<T: Config> Pallet<T> {
        /// Get crypto trail for a content hash
        pub fn get_trail(content_hash: &[u8; 32]) -> Option<CryptoTrail<T>> {
            CryptoTrails::<T>::get(content_hash)
        }

        /// Get creator account for a content hash
        pub fn get_creator(content_hash: &[u8; 32]) -> Option<T::AccountId> {
            CryptoTrails::<T>::get(content_hash).map(|trail| trail.creator)
        }

        /// Get ephemeral public key for a content hash
        pub fn get_ephemeral_pubkey(content_hash: &[u8; 32]) -> Option<[u8; 32]> {
            CryptoTrails::<T>::get(content_hash).map(|trail| trail.ephemeral_pubkey)
        }

        /// Get encrypted CID for a content hash
        pub fn get_encrypted_cid(content_hash: &[u8; 32]) -> Option<[u8; 52]> {
            CryptoTrails::<T>::get(content_hash).map(|trail| trail.encrypted_cid)
        }

        /// Get substrate signature for a content hash
        pub fn get_signature(content_hash: &[u8; 32]) -> Option<[u8; 64]> {
            CryptoTrails::<T>::get(content_hash).map(|trail| trail.substrate_signature)
        }

        /// Schedule a content hash for TTL cleanup
        fn schedule_ttl_cleanup(
            content_hash: &[u8; 32],
            expires_at: BlockNumberFor<T>,
        ) -> DispatchResult {
            TtlCleanup::<T>::try_mutate(expires_at, |maybe_hashes| {
                let hashes = maybe_hashes.get_or_insert_with(|| BoundedVec::new());
                hashes.try_push(*content_hash)
                    .map_err(|_| Error::<T>::TtlCleanupListFull)?;
                Ok::<(), Error<T>>(())
            })?;
            Ok(())
        }

        /// Clean up expired trails for the given block number
        fn cleanup_expired_trails(block_number: BlockNumberFor<T>) {
            if let Some(hashes) = TtlCleanup::<T>::take(block_number) {
                for content_hash in hashes.iter() {
                    // Check and clean expired trail
                    if let Some(trail) = CryptoTrails::<T>::get(content_hash) {
                        if trail.expires_at <= block_number {
                            // Unreserve staked funds
                            T::Currency::unreserve(&trail.creator, trail.staked_amount);
                            
                            CryptoTrails::<T>::remove(content_hash);
                            Self::deposit_event(Event::TrailCleanedUp {
                                content_hash: *content_hash,
                                unstaked_amount: trail.staked_amount,
                            });
                        }
                    }
                }
            }
        }
    }
} 