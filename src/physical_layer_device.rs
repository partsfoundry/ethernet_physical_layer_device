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

/// **Physical layer device identifier**, read from [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`](crate::PHYSICAL_LAYER_DEVICE_ID_1_REGISTER) and then
/// [`PHYSICAL_LAYER_DEVICE_ID_2_REGISTER`](crate::PHYSICAL_LAYER_DEVICE_ID_2_REGISTER) of the device at `bus_address`, with
/// [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`](crate::PHYSICAL_LAYER_DEVICE_ID_1_REGISTER) as the upper half.
///
/// # Errors
///
/// The error of the first of the two reads that fails. No later read is made.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
/// use core::convert::Infallible;
///
/// use ethernet_physical_layer_device::{
///     ClauseTwentyTwoRegister,
///     ManagementDataIo,
///     PhysicalLayerDeviceBusAddress,
///     physical_layer_device_id,
/// };
/// # struct MemoryBus([u16; 32]);
/// # impl ManagementDataIo for MemoryBus {
/// #     type Error = Infallible;
/// #     fn read(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #     ) -> Result<u16, Infallible> {
/// #         Ok(self.0[usize::from(register.get())])
/// #     }
/// #     fn write(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #         value: u16,
/// #     ) -> Result<(), Infallible> {
/// #         self.0[usize::from(register.get())] = value;
/// #         Ok(())
/// #     }
/// # }
/// let mut bus = MemoryBus([0; 32]);
/// bus.0[2] = 0x4f51;
/// bus.0[3] = 0xe91b;
/// let address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid address")?;
/// let id = physical_layer_device_id(&mut bus, address)?;
/// assert_eq!(id.to_bits(), 0x4f51_e91b);
/// # Ok(())
/// # }
/// ```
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

/// **Link up**: reads [`BASIC_MODE_STATUS_REGISTER`](crate::BASIC_MODE_STATUS_REGISTER) of the device at `bus_address`
/// twice and returns the link bit of the second read.
///
/// # Errors
///
/// The error of the first of the two reads that fails. No later read is made.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
/// use core::convert::Infallible;
///
/// use ethernet_physical_layer_device::{
///     ClauseTwentyTwoRegister,
///     ManagementDataIo,
///     PhysicalLayerDeviceBusAddress,
///     is_link_up,
/// };
/// # struct MemoryBus([u16; 32]);
/// # impl ManagementDataIo for MemoryBus {
/// #     type Error = Infallible;
/// #     fn read(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #     ) -> Result<u16, Infallible> {
/// #         Ok(self.0[usize::from(register.get())])
/// #     }
/// #     fn write(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #         value: u16,
/// #     ) -> Result<(), Infallible> {
/// #         self.0[usize::from(register.get())] = value;
/// #         Ok(())
/// #     }
/// # }
/// let mut bus = MemoryBus([0; 32]);
/// bus.0[1] = 0x0004;
/// let address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid address")?;
/// assert!(is_link_up(&mut bus, address)?);
/// # Ok(())
/// # }
/// ```
pub fn is_link_up<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<bool, B::Error> {
    Ok(read_current_status(bus, bus_address)?.has_link_stayed_up_since_last_read())
}

/// **Autonegotiation restart**: reads [`BASIC_MODE_CONTROL_REGISTER`](crate::BASIC_MODE_CONTROL_REGISTER) of the device at
/// `bus_address` and writes it back with autonegotiation enabled and restarted, power-down and
/// isolation cleared, and every other bit as read.
///
/// # Errors
///
/// The error of the read when it fails, in which case nothing is written; otherwise the error of
/// the write when it fails.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
/// use core::convert::Infallible;
///
/// use ethernet_physical_layer_device::{
///     BasicModeControl,
///     ClauseTwentyTwoRegister,
///     ManagementDataIo,
///     PhysicalLayerDeviceBusAddress,
///     read_register,
///     restart_autonegotiation,
/// };
/// # struct MemoryBus([u16; 32]);
/// # impl ManagementDataIo for MemoryBus {
/// #     type Error = Infallible;
/// #     fn read(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #     ) -> Result<u16, Infallible> {
/// #         Ok(self.0[usize::from(register.get())])
/// #     }
/// #     fn write(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #         value: u16,
/// #     ) -> Result<(), Infallible> {
/// #         self.0[usize::from(register.get())] = value;
/// #         Ok(())
/// #     }
/// # }
/// let mut bus = MemoryBus([0; 32]);
/// bus.0[0] = 0x0d00;
/// let address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid address")?;
/// restart_autonegotiation(&mut bus, address)?;
/// let control: BasicModeControl = read_register(&mut bus, address)?;
/// assert!(control.is_autonegotiation_enabled());
/// assert!(control.is_autonegotiation_restart_in_progress());
/// assert!(!control.is_powered_down());
/// assert!(!control.is_isolated());
/// # Ok(())
/// # }
/// ```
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
/// - With the link bit set and autonegotiation on but incomplete, it returns [`Link::Down`];
///   `ukphy_status` leaves the link active with no media.
/// - With the link bit set, autonegotiation complete and no ability shared, it returns
///   [`Link::Down`]; `ukphy_status` leaves the link active with no media.
/// - With autonegotiation off, it reports what [`BASIC_MODE_CONTROL_REGISTER`](crate::BASIC_MODE_CONTROL_REGISTER) selects;
///   `ukphy_status` reports the configured media.
/// - A device whose abilities are 1000BASE-X and no other reads 1000 megabits per second with no
///   duplex whenever its link is up, also with autonegotiation off; `ukphy_status` has no such
///   rule.
/// - It reports no loopback, flow control, or leader or follower role; `ukphy_status` does.
///
/// It reads [`BASIC_MODE_STATUS_REGISTER`](crate::BASIC_MODE_STATUS_REGISTER) twice and keeps the
/// second, then [`BASIC_MODE_CONTROL_REGISTER`](crate::BASIC_MODE_CONTROL_REGISTER),
/// [`AUTONEGOTIATION_ADVERTISEMENT_REGISTER`](crate::AUTONEGOTIATION_ADVERTISEMENT_REGISTER) and
/// [`AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER`](crate::AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER).
/// It reads [`EXTENDED_STATUS_REGISTER`](crate::EXTENDED_STATUS_REGISTER) only when
/// [`BASIC_MODE_STATUS_REGISTER`](crate::BASIC_MODE_STATUS_REGISTER) reports extended status, and
/// [`CONTROL_1000BASE_T_REGISTER`](crate::CONTROL_1000BASE_T_REGISTER) and then
/// [`STATUS_1000BASE_T_REGISTER`](crate::STATUS_1000BASE_T_REGISTER) only when
/// [`EXTENDED_STATUS_REGISTER`](crate::EXTENDED_STATUS_REGISTER) also reports 1000BASE-T.
///
/// It decodes the twisted-pair base page of clause 28 and the 1000BASE-T layout only. The resolved
/// speed of a MultiGBASE-T device comes from a register of the driver's own while register 7.33 is
/// held.
///
/// # Errors
///
/// The error of the first read that fails. No later read is made.
///
/// # Examples
///
/// ```
/// # fn main() -> Result<(), Box<dyn core::error::Error>> {
/// use core::convert::Infallible;
///
/// use ethernet_link_state::{
///     Duplex,
///     Link,
///     MegabitsPerSecond,
///     Up,
/// };
///
/// use ethernet_physical_layer_device::{
///     ClauseTwentyTwoRegister,
///     ManagementDataIo,
///     PhysicalLayerDeviceBusAddress,
///     read_link,
/// };
/// # struct MemoryBus([u16; 32]);
/// # impl ManagementDataIo for MemoryBus {
/// #     type Error = Infallible;
/// #     fn read(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #     ) -> Result<u16, Infallible> {
/// #         Ok(self.0[usize::from(register.get())])
/// #     }
/// #     fn write(
/// #         &mut self,
/// #         _bus_address: PhysicalLayerDeviceBusAddress,
/// #         register: ClauseTwentyTwoRegister,
/// #         value: u16,
/// #     ) -> Result<(), Infallible> {
/// #         self.0[usize::from(register.get())] = value;
/// #         Ok(())
/// #     }
/// # }
/// let mut bus = MemoryBus([0; 32]);
/// bus.0[0] = 0x1000;
/// bus.0[1] = 0x7924;
/// bus.0[4] = 0x01e1;
/// bus.0[5] = 0x01e1;
/// bus.0[9] = 0x0300;
/// bus.0[10] = 0x0c00;
/// bus.0[15] = 0x3000;
/// let address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid address")?;
/// let link = read_link(&mut bus, address)?;
/// let gigabit = Up::new(Some(MegabitsPerSecond::new(1000)), Some(Duplex::Full));
/// assert_eq!(link, Link::Up(gigabit));
/// # Ok(())
/// # }
/// ```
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
