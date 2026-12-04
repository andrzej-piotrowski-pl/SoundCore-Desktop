use async_trait::async_trait;
use tokio::sync::watch;

use crate::{
    api::device,
    devices::soundcore::common::{
        packet::{self, Command},
        packet_manager::PacketHandler,
    },
};

/// The Liberty 5 Pro Max pushes `[0x0b, 0x02]` unsolicited and often. Captured
/// bodies alternate between two shapes:
///
/// ```text
/// [0]
/// [1, 0xBB, 0x9D, 0x87, 0xBE, 0xBF, 0xC0]
/// ```
///
/// **What this is has not been established.** Adjacency to `[0x0b, 0x01]`
/// (dual connections / multipoint device list) first suggested a link-state
/// notification, with the six bytes as a peer address. Decoding a full session
/// argues against it: the packet fires hundreds of times - a dozen within ten
/// seconds - which is far too often for connect/disconnect events, and the six
/// bytes never change. Read as signed they are -69, -99, -121, -66, -65, -64,
/// which looks more like dB-scale telemetry than an address.
///
/// Both readings remain guesses. Do not build a multipoint feature on either
/// without first correlating captures against a known action.
///
/// This handler therefore only logs. D1204 registers no dual-connections
/// module, so there is no state to update, and the write side of that family
/// (`0x0b81`..`0x0b84`) can drop or unpair the user's phone - not something to
/// trigger from a packet whose meaning is unknown. Registering it keeps a
/// packet the device sends constantly out of the unhandled-packet warnings.
pub struct DualConnectionsStatusPacketHandler;

impl DualConnectionsStatusPacketHandler {
    pub const COMMAND: Command = Command([0x0b, 0x02]);
}

#[async_trait]
impl<T> PacketHandler<T> for DualConnectionsStatusPacketHandler
where
    T: Send + Sync,
{
    async fn handle_packet(
        &self,
        _state: &watch::Sender<T>,
        packet: &packet::Inbound,
    ) -> device::Result<()> {
        // Logged as raw bytes: naming the fields would assert a meaning that
        // has not been established.
        tracing::debug!("0x0b02 status push: {:02X?}", packet.body);
        Ok(())
    }
}
