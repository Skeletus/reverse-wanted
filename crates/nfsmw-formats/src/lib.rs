//! Bounded readers for the PC assets observed in this repository's investigation.
//! This is a partial asset interpretation, not a renderer or a complete game engine.
pub mod chunk;
pub mod dxt;
pub mod effect_registry;
pub mod event_barriers;
pub mod geometry;
pub mod huff;
pub mod jdlz;
pub mod minimap;
pub mod pack;
pub mod mesh;
pub mod plain_tpk;
pub mod prop_hierarchy;
pub mod prop_sequence;
pub mod props;
pub mod race_barriers;
pub mod road_network;
pub mod scenery;
pub mod texture;
pub mod weather;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(pub &'static str);
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
pub(crate) fn u32le(bytes: &[u8], at: usize) -> Result<u32> {
    let end = at.checked_add(4).ok_or(Error("offset overflow"))?;
    let value = bytes.get(at..end).ok_or(Error("truncated u32"))?;
    Ok(u32::from_le_bytes(
        value.try_into().map_err(|_| Error("truncated u32"))?,
    ))
}
pub mod collision;
pub mod feng;
pub mod language;
pub mod world_mesh;
pub mod world_visibility;
