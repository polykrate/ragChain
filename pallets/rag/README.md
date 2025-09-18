# RAG Pallet with Tag Search

The RAG (Retrieval-Augmented Generation) pallet provides functionality for storing and searching metadata using tags with an efficient runtime API.

## Features

### Tag Search Functionality

The pallet includes a powerful tag search system that allows finding RAG metadata by multiple tags using AND logic.

#### Search Limitations
- **Max tag length**: 15 bytes per tag
- **Max tags per query**: 10 tags 
- **Max results**: 10 results per query
- **Early termination**: Stops iteration when 10 results are found for performance

#### Using the Runtime API

External clients can use the `RagApi` runtime API to search for metadata:

```rust
// Example: Search for metadata with tags "blockchain" and "defi"
let tags = vec![
    b"blockchain".to_vec(),
    b"defi".to_vec()
];

// Call the runtime API
let results = api.find_by_tags(tags).await?;

// Results is a BTreeMap<[u8; 32], Vec<u8>>
// Key: 32-byte Blake2-256 hash of the metadata
// Value: SCALE-encoded RagMetadata
for (hash, encoded_metadata) in results {
    // Decode the metadata
    let metadata: RagMetadata = parity_scale_codec::Decode::decode(&mut &encoded_metadata[..])?;
    println!("Found metadata: {:?}", metadata);
}
```

#### Input Validation

The API automatically validates and filters inputs:
- Tags longer than 15 bytes are filtered out
- Only the first 10 tags are processed
- Invalid tags are gracefully handled

#### Storage and Logic

- **Storage**: `RagStorage<T>` maps Blake2-256 hash → RagMetadata
- **Search Logic**: AND operation (ALL specified tags must be present)
- **Performance**: Early termination after 10 results

## Usage Example

```rust
// Store metadata with tags
let tags = vec![
    BoundedVec::try_from(b"blockchain".to_vec()).unwrap(),
    BoundedVec::try_from(b"defi".to_vec()).unwrap(),
    BoundedVec::try_from(b"smart-contracts".to_vec()).unwrap(),
];

// Store the metadata
Rag::store_metadata(
    origin,
    instruction_cid,
    resource_cid, 
    coordination_cid,
    steps,
    name,
    description,
    tags,
    ttl_extension
)?;

// Later, search for it
let search_results = api.find_by_tags(vec![
    b"blockchain".to_vec(),
    b"defi".to_vec()
]).await?;
```

## Algorithm Preservation

This implementation preserves the exact algorithm logic from the original runtime:
- Same validation rules
- Same search logic (AND operation)
- Same performance optimizations
- Same result limits 