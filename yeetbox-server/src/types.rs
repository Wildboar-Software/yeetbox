pub type FileSystemId = u64;

pub const ROOT_FSID: FileSystemId = 0;

/**
 * I highly doubt it would ever be viable to define more than 2^16
 * storage tiers. Human users could never reason about that many
 * tiers or decide between them.
 */
pub type StorageTierId = u16;

// FIXME: Actually allow the user to request a storage tier and route the blob accordingly.
pub const DEFAULT_STORAGE_TIER: StorageTierId = 0;
