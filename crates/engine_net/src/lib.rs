//! Portless P2P Co-op networking built on `iroh 1.7` Room Codes for Minigore 2: Zombies Remastered.

pub mod protocol;
pub mod session;

pub use protocol::{
    decode_packet, decode_room_code, encode_packet, encode_room_code, NetBarrelState,
    NetBossState, NetLobbyPlayer, NetLobbyState, NetLootState, NetMessage, NetMode,
    NetPlayerInput, NetPlayerState, NetProjectileState, NetVfxHint, NetWorldSnapshot,
    NetZombieState, ALPN, MAX_COOP_PLAYERS,
};
pub use session::{NetEvent, NetRole, NetSession, NetStatus};
