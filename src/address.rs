//! The addresses on the management data input/output (MDIO) bus of IEEE (Institute of Electrical
//! and Electronics Engineers) 802.3, each checked against the width the standard gives it.

/// **Physical layer device bus address**, a number from 0 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalLayerDeviceBusAddress(u8);

impl PhysicalLayerDeviceBusAddress {
    /// **Physical layer device bus address from a number**: [`None`] above 31, which the standard's five bits cannot hold.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= 31 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// **Physical layer device bus address as a number**.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// **Clause 22 register number**, a number from 0 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClauseTwentyTwoRegister(u8);

impl ClauseTwentyTwoRegister {
    /// **Clause 22 register number from a number**: [`None`] above 31, which the standard's five bits cannot hold.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= 31 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// **Clause 22 register number as a number**.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// **Management data input/output (MDIO) manageable device address**, the standard's "device address", a number from 0 to 31.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ManageableDeviceAddress(u8);

impl ManageableDeviceAddress {
    /// **Management data input/output (MDIO) manageable device address from a number**: [`None`] above 31, which the standard's five bits cannot hold.
    #[must_use]
    pub const fn new(number: u8) -> Option<Self> {
        if number <= 31 {
            Some(Self(number))
        } else {
            None
        }
    }

    /// **Management data input/output (MDIO) manageable device address as a number**, the standard's "device address".
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }
}

/// **Clause 45 register address** within one manageable device, a 16-bit number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ClauseFortyFiveRegister(u16);

impl ClauseFortyFiveRegister {
    /// **Clause 45 register address from a number**: every 16-bit number is one.
    #[must_use]
    pub const fn new(number: u16) -> Self {
        Self(number)
    }

    /// **Clause 45 register address as a number**.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}
