//! The management data input/output (MDIO) bus: the trait a driver implements, typed access to one
//! register, and the access window that reaches a clause 45 register through two clause 22
//! registers.
//!
//! The clauses are those of IEEE (Institute of Electrical and Electronics Engineers) 802.3. The
//! window is registers 13 and 14.

use crate::address::{
    ClauseFortyFiveRegister, ClauseTwentyTwoRegister, ManageableDeviceAddress,
    PhysicalLayerDeviceBusAddress,
};
use crate::registers::{
    MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER, MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER,
    ManageableDeviceAccessControl, ManageableDeviceAccessFunction, RegisterLocation, RegisterValue,
    WritableRegisterValue,
};

/// **Management data input/output (MDIO) bus**, the standard's management interface, as a driver
/// gives it: a clause 22 read and a clause 22 write, with two provided methods that reach clause 45
/// registers through the access window.
///
/// # What an implementation guarantees
///
/// - Each call to [`read`](Self::read) or [`write`](Self::write) is one complete transaction on the
///   bus, finished before the call returns.
/// - A read returns what the device holds now. Its registers change on their own, such as the link
///   status and the progress of autonegotiation, so an implementation never skips a read or answers
///   it from a cache.
/// - The order of the calls is the order on the bus.
///
/// A vendor's extended register takes an address write and then a data access, as two calls, and no
/// other access to the device may come between them. An implementation cannot see that the two
/// calls belong together, so the caller keeps everyone else off a shared bus for the whole pair.
/// The trait has no method that holds a lock across a vendor's extended register's two calls, so
/// whoever owns the bus takes the lock and passes the driver an inner bus that does not lock. For
/// clause 45 registers, the next section says how an override does this.
///
/// # A bus that shares the management lines with firmware
///
/// A bus that shares the management lines with firmware behind a lock overrides the two clause 45
/// methods, [`read_manageable_device_register`](Self::read_manageable_device_register) and
/// [`write_manageable_device_register`](Self::write_manageable_device_register), to hold the lock
/// across the whole sequence.
///
/// If the bus's own [`read`](Self::read) and [`write`](Self::write) take that lock, an override
/// that locks and then passes the bus itself to [`read_through_access_window`] or
/// [`write_through_access_window`] deadlocks on a non-reentrant lock. Such an override passes the
/// helper an inner bus that does not lock, or writes the five calls itself.
///
/// A direct call to a helper bypasses any override, so drivers call the trait methods.
pub trait ManagementDataIo {
    /// **Bus error**, what a failed read or write returns.
    type Error: core::fmt::Debug;

    /// **Clause 22 register read** from the physical layer device at `bus_address`.
    ///
    /// The access window helpers call this method. A bus that takes a firmware lock here overrides
    /// the two clause 45 methods as the documentation of [`ManagementDataIo`] describes.
    ///
    /// # Errors
    ///
    /// The error of the bus, when this read fails.
    fn read(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Self::Error>;

    /// **Clause 22 register write** of `value` to the physical layer device at `bus_address`.
    ///
    /// The access window helpers call this method. A bus that takes a firmware lock here overrides
    /// the two clause 45 methods as the documentation of [`ManagementDataIo`] describes.
    ///
    /// # Errors
    ///
    /// The error of the bus, when this write fails.
    fn write(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Self::Error>;

    /// **Clause 45 register read** of one register of one manageable device. The provided method
    /// runs [`read_through_access_window`].
    ///
    /// A bus that shares the management lines with firmware behind a lock overrides this method to
    /// hold the lock across the whole sequence. If its own `read` and `write` take that lock, the
    /// override must not lock and then pass the bus itself to the helper, which deadlocks on a
    /// non-reentrant lock: it passes an inner bus that does not lock, or writes the five calls
    /// itself. Drivers call this method and not the helper, which bypasses any override.
    ///
    /// # Errors
    ///
    /// The error of the first call of the window sequence that fails.
    fn read_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
    ) -> Result<u16, Self::Error> {
        read_through_access_window(self, bus_address, device, register)
    }

    /// **Clause 45 register write** of `value` to one register of one manageable device. The
    /// provided method runs [`write_through_access_window`].
    ///
    /// A bus that shares the management lines with firmware behind a lock overrides this method to
    /// hold the lock across the whole sequence. If its own `read` and `write` take that lock, the
    /// override must not lock and then pass the bus itself to the helper, which deadlocks on a
    /// non-reentrant lock: it passes an inner bus that does not lock, or writes the five calls
    /// itself. Drivers call this method and not the helper, which bypasses any override.
    ///
    /// # Errors
    ///
    /// The error of the first call of the window sequence that fails.
    fn write_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
        value: u16,
    ) -> Result<(), Self::Error> {
        write_through_access_window(self, bus_address, device, register, value)
    }
}

// The calls name `T`: a method call on `*self` would call this implementation again.
impl<T: ManagementDataIo + ?Sized> ManagementDataIo for &mut T {
    type Error = T::Error;

    fn read(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Self::Error> {
        T::read(self, bus_address, register)
    }

    fn write(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Self::Error> {
        T::write(self, bus_address, register, value)
    }

    fn read_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
    ) -> Result<u16, Self::Error> {
        T::read_manageable_device_register(self, bus_address, device, register)
    }

    fn write_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
        value: u16,
    ) -> Result<(), Self::Error> {
        T::write_manageable_device_register(self, bus_address, device, register, value)
    }
}

/// **Typed register read**: the register of `T`, read from the physical layer device at
/// `bus_address`. A clause 45 register is read through
/// [`ManagementDataIo::read_manageable_device_register`].
///
/// # Errors
///
/// The error of the clause 22 read, or of the clause 45 read, when it fails.
pub fn read_register<T: RegisterValue, B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<T, B::Error> {
    let bits = match T::LOCATION {
        RegisterLocation::ClauseTwentyTwo(register) => bus.read(bus_address, register)?,
        RegisterLocation::ManageableDevice(device, register) => {
            bus.read_manageable_device_register(bus_address, device, register)?
        }
    };
    Ok(T::from_bits(bits))
}

/// **Typed register write**: `value`, written to its register of the physical layer device at
/// `bus_address`. A clause 45 register is written through
/// [`ManagementDataIo::write_manageable_device_register`].
///
/// # Errors
///
/// The error of the clause 22 write, or of the clause 45 write, when it fails.
pub fn write_register<T: WritableRegisterValue, B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
    value: T,
) -> Result<(), B::Error> {
    match T::LOCATION {
        RegisterLocation::ClauseTwentyTwo(register) => {
            bus.write(bus_address, register, value.to_bits())
        }
        RegisterLocation::ManageableDevice(device, register) => {
            bus.write_manageable_device_register(bus_address, device, register, value.to_bits())
        }
    }
}

/// **Typed register modify**: reads the register of `T` with [`read_register`], applies `change`,
/// writes the result with [`write_register`] and returns the value it wrote.
///
/// On a clause 45 register this is two window sequences, a read and then a write. A bus holds its
/// lock for each and not across both, and there is no atomic clause 45 modify.
///
/// # Errors
///
/// The error of the read when it fails, in which case nothing is written; otherwise the error of
/// the write when it fails.
pub fn modify_register<T: WritableRegisterValue, B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
    change: impl FnOnce(T) -> T,
) -> Result<T, B::Error> {
    let value = change(read_register(bus, bus_address)?);
    write_register(bus, bus_address, value)?;
    Ok(value)
}

/// **Clause 45 register read through the access window**, registers 13 and 14 of clause 22, in five
/// calls of [`ManagementDataIo::read`] and [`ManagementDataIo::write`]. The last one writes 0 to
/// register 13, as OpenBSD's `igc` driver does (`__igc_access_xmdio_reg` in
/// `sys/dev/pci/igc_phy.c`).
///
/// A direct call to this helper bypasses any override of
/// [`ManagementDataIo::read_manageable_device_register`], so drivers call the trait method. A bus
/// that shares the management lines with firmware behind a lock overrides that method to hold the
/// lock across the whole sequence. If its own `read` and `write` take that lock, the override
/// passes this helper an inner bus that does not lock, or writes the five calls itself: passing
/// itself while it holds the lock deadlocks on a non-reentrant lock.
///
/// # Errors
///
/// The error of the first of the five calls that fails. No later call is made. Register 13 is not
/// restored, so it can still select the device and function of the failed access.
pub fn read_through_access_window<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
    device: ManageableDeviceAddress,
    register: ClauseFortyFiveRegister,
) -> Result<u16, B::Error> {
    open_access_window(bus, bus_address, device, register)?;
    let value = bus.read(bus_address, MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER)?;
    close_access_window(bus, bus_address)?;
    Ok(value)
}

/// **Clause 45 register write through the access window**, registers 13 and 14 of clause 22, in
/// five calls of [`ManagementDataIo::write`]. The last one writes 0 to register 13, as OpenBSD's
/// `igc` driver does (`__igc_access_xmdio_reg` in `sys/dev/pci/igc_phy.c`).
///
/// A direct call to this helper bypasses any override of
/// [`ManagementDataIo::write_manageable_device_register`], so drivers call the trait method. A bus
/// that shares the management lines with firmware behind a lock overrides that method to hold the
/// lock across the whole sequence. If its own `read` and `write` take that lock, the override
/// passes this helper an inner bus that does not lock, or writes the five calls itself: passing
/// itself while it holds the lock deadlocks on a non-reentrant lock.
///
/// # Errors
///
/// The error of the first of the five calls that fails. No later call is made. Register 13 is not
/// restored, so it can still select the device and function of the failed access.
pub fn write_through_access_window<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
    device: ManageableDeviceAddress,
    register: ClauseFortyFiveRegister,
    value: u16,
) -> Result<(), B::Error> {
    open_access_window(bus, bus_address, device, register)?;
    bus.write(
        bus_address,
        MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER,
        value,
    )?;
    close_access_window(bus, bus_address)
}

/// The three writes that leave register 14 standing for `register` of `device`.
fn open_access_window<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
    device: ManageableDeviceAddress,
    register: ClauseFortyFiveRegister,
) -> Result<(), B::Error> {
    let control = |function| {
        ManageableDeviceAccessControl::from_bits(0)
            .with_access_function(function)
            .with_device_address(device)
            .to_bits()
    };
    bus.write(
        bus_address,
        MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER,
        control(ManageableDeviceAccessFunction::Address),
    )?;
    bus.write(
        bus_address,
        MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER,
        register.get(),
    )?;
    bus.write(
        bus_address,
        MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER,
        control(ManageableDeviceAccessFunction::DataNoPostIncrement),
    )
}

/// The write of 0 to register 13 that ends a window sequence.
fn close_access_window<B: ManagementDataIo + ?Sized>(
    bus: &mut B,
    bus_address: PhysicalLayerDeviceBusAddress,
) -> Result<(), B::Error> {
    bus.write(bus_address, MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER, 0)
}
