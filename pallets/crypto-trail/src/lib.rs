#![cfg_attr(not(feature = "std"), no_std)]

//! # Crypto Trail Pallet
//!
//! A pallet for storing cryptographic trails with encrypted CIDs, ephemeral keys,
//! nonces, coordination hashes, and Substrate account signatures.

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
		traits::{Get, StorageVersion},
	};
	use frame_system::pallet_prelude::*;
	use core::marker::PhantomData;
	use crate::weights::WeightInfo;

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
        /// Hash32 for coordination (32 bytes)
        pub coordination_hash: [u8; 32],
        /// Electronic signature from Substrate account (Sr25519/Ed25519 - 64 bytes)
        pub substrate_signature: [u8; 64],
        /// Block number when the trail was created
        pub created_at: BlockNumberFor<T>,
        /// Block number when the trail expires
        pub expires_at: BlockNumberFor<T>,
    }

    /// Storage map for crypto trails indexed by coordination hash
    #[pallet::storage]
    #[pallet::getter(fn crypto_trails)]
    pub type CryptoTrails<T: Config> = StorageMap<
        Hasher = Blake2_128Concat,
        Key = [u8; 32], // coordination_hash as key
        Value = CryptoTrail<T>,
        QueryKind = OptionQuery,
    >;

    /// Storage map for TTL cleanup, maps block numbers to coordination hashes that expire at that block
    #[pallet::storage]
    #[pallet::getter(fn ttl_cleanup)]
    pub type TtlCleanup<T: Config> = StorageMap<
        Hasher = Blake2_128Concat,
        Key = BlockNumberFor<T>,
        Value = BoundedVec<[u8; 32], ConstU32<1000>>, // coordination_hashes instead of AccountIds
        QueryKind = OptionQuery,
    >;

    /// Events emitted by the crypto trail pallet
    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config> {
        /// A crypto trail was stored successfully
        TrailStored {
            creator: T::AccountId,
            coordination_hash: [u8; 32],
            encrypted_cid: [u8; 52],
            ephemeral_pubkey: [u8; 32],
            cid_nonce: [u8; 12],
            content_nonce: [u8; 12],
            substrate_signature: [u8; 64],
            expires_at: BlockNumberFor<T>,
        },
        /// A crypto trail was extended
        TrailExtended {
            coordination_hash: [u8; 32],
            new_expires_at: BlockNumberFor<T>,
        },
        /// A crypto trail was automatically cleaned up due to expiration
        TrailCleanedUp {
            coordination_hash: [u8; 32],
        },
    }

            /// Errors that can occur in the crypto trail pallet
        #[pallet::error]
        	pub enum Error<T> {
            /// The crypto trail was not found for this coordination hash
            TrailNotFound,
            /// Invalid nonce provided
            InvalidNonce,
            /// Invalid signature provided
            InvalidSignature,
            /// TTL cleanup list is full for this block
            TtlCleanupListFull,
            /// Trail already exists for this coordination hash
            TrailAlreadyExists,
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
            coordination_hash: [u8; 32],
            substrate_signature: [u8; 64],
        ) -> DispatchResultWithPostInfo {
            let who = ensure_signed(origin)?;
            let current_block = frame_system::Pallet::<T>::block_number();
            let expires_at = current_block + T::DefaultTtl::get();

            // Check if trail already exists - prevent modification
            ensure!(
                !CryptoTrails::<T>::contains_key(&coordination_hash),
                Error::<T>::TrailAlreadyExists
            );

            // Create the crypto trail structure
            let trail = CryptoTrail {
                creator: who.clone(),
                encrypted_cid,
                ephemeral_pubkey,
                cid_nonce,
                content_nonce,
                coordination_hash,
                substrate_signature,
                created_at: current_block,
                expires_at,
            };

            // Store the trail using coordination_hash as key
            CryptoTrails::<T>::insert(&coordination_hash, &trail);

            // Schedule TTL cleanup
            Self::schedule_ttl_cleanup(&coordination_hash, expires_at)?;

            // Emit event
            Self::deposit_event(Event::TrailStored {
                creator: who,
                coordination_hash,
                encrypted_cid,
                ephemeral_pubkey,
                cid_nonce,
                content_nonce,
                substrate_signature,
                expires_at,
            });

            Ok(().into())
        }

        /// Extend the crypto trail TTL by 6 months
        #[pallet::call_index(1)]
        #[pallet::weight(T::WeightInfo::extend_trail())]
        pub fn extend_trail(
            origin: OriginFor<T>,
            coordination_hash: [u8; 32],
        ) -> DispatchResultWithPostInfo {
            let _who = ensure_signed(origin)?;

            // Get existing trail
            let mut trail = CryptoTrails::<T>::get(&coordination_hash).ok_or(Error::<T>::TrailNotFound)?;

            // Remove old TTL cleanup entry
            TtlCleanup::<T>::try_mutate(&trail.expires_at, |maybe_hashes| {
                if let Some(hashes) = maybe_hashes {
                    hashes.retain(|hash| hash != &coordination_hash);
                    if hashes.is_empty() {
                        *maybe_hashes = None;
                    }
                }
                Ok::<(), Error<T>>(())
            }).ok();

            // Extend the TTL by 6 months
            let new_expires_at = trail.expires_at + T::ExtensionPeriod::get();
            trail.expires_at = new_expires_at;

            // Update the trail
            CryptoTrails::<T>::insert(&coordination_hash, &trail);

            // Schedule new TTL cleanup
            Self::schedule_ttl_cleanup(&coordination_hash, new_expires_at)?;

            // Emit event
            Self::deposit_event(Event::TrailExtended {
                coordination_hash,
                new_expires_at,
            });

            Ok(().into())
        }

        /// Ping a crypto trail and return its data via event
        #[pallet::call_index(2)]
        #[pallet::weight(T::WeightInfo::ping_trail())]
        pub fn ping_trail(
            origin: OriginFor<T>,
            coordination_hash: [u8; 32],
        ) -> DispatchResultWithPostInfo {
            let _who = ensure_signed(origin)?;

            // Get existing trail
            let trail = CryptoTrails::<T>::get(&coordination_hash).ok_or(Error::<T>::TrailNotFound)?;

            // Emit event with all trail data
            Self::deposit_event(Event::TrailStored {
                creator: trail.creator,
                coordination_hash: trail.coordination_hash,
                encrypted_cid: trail.encrypted_cid,
                ephemeral_pubkey: trail.ephemeral_pubkey,
                cid_nonce: trail.cid_nonce,
                content_nonce: trail.content_nonce,
                substrate_signature: trail.substrate_signature,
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
        /// Get crypto trail for a coordination hash
        pub fn get_trail(coordination_hash: &[u8; 32]) -> Option<CryptoTrail<T>> {
            CryptoTrails::<T>::get(coordination_hash)
        }

        /// Get creator account for a coordination hash
        pub fn get_creator(coordination_hash: &[u8; 32]) -> Option<T::AccountId> {
            CryptoTrails::<T>::get(coordination_hash).map(|trail| trail.creator)
        }

        /// Get ephemeral public key for a coordination hash
        pub fn get_ephemeral_pubkey(coordination_hash: &[u8; 32]) -> Option<[u8; 32]> {
            CryptoTrails::<T>::get(coordination_hash).map(|trail| trail.ephemeral_pubkey)
        }

        /// Get encrypted CID for a coordination hash
        pub fn get_encrypted_cid(coordination_hash: &[u8; 32]) -> Option<[u8; 52]> {
            CryptoTrails::<T>::get(coordination_hash).map(|trail| trail.encrypted_cid)
        }

        /// Get substrate signature for a coordination hash
        pub fn get_signature(coordination_hash: &[u8; 32]) -> Option<[u8; 64]> {
            CryptoTrails::<T>::get(coordination_hash).map(|trail| trail.substrate_signature)
        }

        /// Schedule a coordination hash for TTL cleanup
        fn schedule_ttl_cleanup(
            coordination_hash: &[u8; 32],
            expires_at: BlockNumberFor<T>,
        ) -> DispatchResult {
            TtlCleanup::<T>::try_mutate(expires_at, |maybe_hashes| {
                let hashes = maybe_hashes.get_or_insert_with(|| BoundedVec::new());
                hashes.try_push(*coordination_hash)
                    .map_err(|_| Error::<T>::TtlCleanupListFull)?;
                Ok::<(), Error<T>>(())
            })?;
            Ok(())
        }

        /// Clean up expired trails for the given block number
        fn cleanup_expired_trails(block_number: BlockNumberFor<T>) {
            if let Some(hashes) = TtlCleanup::<T>::take(block_number) {
                for coordination_hash in hashes.iter() {
                    // Check and clean expired trail
                    if let Some(trail) = CryptoTrails::<T>::get(coordination_hash) {
                        if trail.expires_at <= block_number {
                            CryptoTrails::<T>::remove(coordination_hash);
                            Self::deposit_event(Event::TrailCleanedUp {
                                coordination_hash: *coordination_hash,
                            });
                        }
                    }
                }
            }
        }
    }
} 