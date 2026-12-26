//! What a driver asks of a physical (PHY) layer device over its bus: its identifier, its link and
//! a restart of autonegotiation.

use ethernet_link_state::Link;

use crate::address::PhysicalLayerDeviceBusAddress;
use crate::bus::{ManagementDataIo, modify_register, read_register};
use crate::link::{has_1000base_t_registers, link_from_registers};
use crate::registers::{
    AutonegotiationAdvertisement, AutonegotiationLinkPartnerAbility, BasicModeControl,
    BasicModeStatus, Control1000BaseT, ExtendedStatus, PhysicalLayerDeviceId,
    PhysicalLayerDeviceIdRegister1, PhysicalLayerDeviceIdRegister2, RegisterValue, Status1000BaseT,
};

/// **Physical layer device identifier**, read from register 2 and then register 3 of the device at
/// `bus_address`, with register 2 as the upper half.
///
/// # Errors
///
/// The error of the first of the two reads that fails. No later read is made.
pub fn physical_layer_device_id<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<PhysicalLayerDeviceId, B::Error> {
    let high: PhysicalLayerDeviceIdRegister1 = read_register(bus, bus_address)?;
    let low: PhysicalLayerDeviceIdRegister2 = read_register(bus, bus_address)?;
    Ok(PhysicalLayerDeviceId::from_bits(
        (u32::from(high.to_bits()) << 16) + u32::from(low.to_bits()),
    ))
}

/// Register 1 of the device, read twice. The link bit latches low, so the first read reports a
/// loss since the read before it and the second reports the link as it is now.
fn read_current_status<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<BasicModeStatus, B::Error> {
    let _: BasicModeStatus = read_register(bus, bus_address)?;
    read_register(bus, bus_address)
}

/// **Link up**: reads register 1 of the device at `bus_address` twice and returns the link bit of
/// the second read.
///
/// # Errors
///
/// The error of the first of the two reads that fails. No later read is made.
pub fn is_link_up<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<bool, B::Error> {
    Ok(read_current_status(bus, bus_address)?.has_link_stayed_up_since_last_read())
}

/// **Autonegotiation restart**: reads register 0 of the device at `bus_address` and writes it
/// back with autonegotiation enabled and restarted, power-down and isolation cleared, and every
/// other bit as read.
///
/// # Errors
///
/// The error of the read when it fails, in which case nothing is written; otherwise the error of
/// the write when it fails.
pub fn restart_autonegotiation<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<(), B::Error> {
    modify_register(bus, bus_address, |control: BasicModeControl| {
        control
            .with_autonegotiation(true)
            .with_autonegotiation_restart(true)
            .with_power_down(false)
            .with_isolation(false)
    })?;
    Ok(())
}

/// **Link of the device** at `bus_address`: its speed and duplex, or down. The decode follows
/// OpenBSD's `ukphy_status` (`sys/dev/mii/ukphy_subr.c`) and differs from it in these ways:
///
/// - It keeps the second read of register 1; `ukphy_status` combines both reads.
/// - With the link bit set and autonegotiation on but incomplete, it returns `Link::Down`;
///   `ukphy_status` leaves the link active with no media.
/// - With the link bit set, autonegotiation complete and no ability shared, it returns
///   `Link::Down`; `ukphy_status` leaves the link active with no media.
/// - With autonegotiation off, it reports what register 0 selects; `ukphy_status` reports the
///   configured media.
/// - A device whose abilities are 1000BASE-X and no other reads 1000 megabits per second with no
///   duplex whenever its link is up, also with autonegotiation off; `ukphy_status` has no such
///   rule.
/// - It reports no loopback, flow control, or leader or follower role; `ukphy_status` does.
///
/// It reads register 1 twice and keeps the second, then registers 0, 4 and 5. It reads register 15
/// only when register 1 reports extended status, and registers 9 and then 10 only when register 15
/// also reports 1000BASE-T.
///
/// It decodes the twisted-pair base page of clause 28 and the 1000BASE-T layout only. The resolved
/// speed of a MultiGBASE-T device comes from a register of the driver's own while register 7.33 is
/// held.
///
/// # Errors
///
/// The error of the first read that fails. No later read is made.
pub fn read_link<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<Link, B::Error> {
    let status = read_current_status(bus, bus_address)?;
    let control: BasicModeControl = read_register(bus, bus_address)?;
    let advertisement: AutonegotiationAdvertisement = read_register(bus, bus_address)?;
    let partner: AutonegotiationLinkPartnerAbility = read_register(bus, bus_address)?;
    let extended = if status.supports_extended_status() {
        read_register(bus, bus_address)?
    } else {
        ExtendedStatus::from_bits(0)
    };
    let (control_1000base_t, status_1000base_t) = if has_1000base_t_registers(status, extended) {
        (
            read_register(bus, bus_address)?,
            read_register(bus, bus_address)?,
        )
    } else {
        (
            Control1000BaseT::from_bits(0),
            Status1000BaseT::from_bits(0),
        )
    };
    Ok(link_from_registers(
        status,
        control,
        advertisement,
        partner,
        extended,
        control_1000base_t,
        status_1000base_t,
    ))
}
