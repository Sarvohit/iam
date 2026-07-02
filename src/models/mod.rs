// models/mod.rs — Database row types
//
// Each struct here maps directly to one database table.
// SQLx uses these to deserialise query results.
// Serde uses them to serialise/deserialise JSON for the API.

pub mod user;
pub mod organization;
pub mod role;
pub mod permission;
pub mod membership;
pub mod session;
pub mod api_key;
pub mod audit_log;
