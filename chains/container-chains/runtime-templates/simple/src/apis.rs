/// Runtime APIs for the Simple Container Chain runtime.
/// 
/// This module defines custom runtime APIs that external clients can use
/// to query specific functionality that is not available through standard
/// extrinsics or storage queries.

use alloc::{collections::BTreeMap, vec::Vec};

sp_api::decl_runtime_apis! {
    /// RAG Query API for external clients
    /// Runtime API for querying RAG metadata 
    /// Following Substrate best practices for safe, efficient queries
    pub trait RagApi {
        /// Query RAG metadata by tags (AND logic)
        /// 
        /// # Parameters
        /// - `tags`: Vector of tags (each max 15 bytes, up to 10 tags total)
        ///   Tags longer than 15 bytes will be filtered out
        ///   Only first 10 tags will be processed
        /// 
        /// # Returns
        /// - `BTreeMap<Hash, EncodedMetadata>`: Max 10 results
        /// - Hash: 32-byte Blake2-256 hash of the metadata 
        /// - EncodedMetadata: SCALE-encoded RagMetadata
        /// 
        /// # Performance
        /// - Early termination at 10 results
        /// - Input validation prevents DoS attacks
        /// - Graceful handling of oversized inputs
        fn find_by_tags(
            tags: Vec<Vec<u8>>
        ) -> BTreeMap<[u8; 32], Vec<u8>>;
    }
} 