//! The clause 22 and clause 45 registers: their numbers, one type for each register's value, and
//! the names of their fields.
//!
//! The register names are those of IEEE (Institute of Electrical and Electronics Engineers) 802.3.
//! The names a BSD (Berkeley Software Distribution) system gives them are in the documentation of
//! each item and in its documentation aliases.

use ethernet_link_state::MegabitsPerSecond;

use crate::address::{ClauseFortyFiveRegister, ClauseTwentyTwoRegister, ManageableDeviceAddress};

/// **Basic mode control register, the standard's "Control" register** (register 0; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_BMCR")]
pub const BASIC_MODE_CONTROL_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(0).unwrap();

/// **Basic mode status register, the standard's "Status" register** (register 1; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_BMSR")]
pub const BASIC_MODE_STATUS_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(1).unwrap();

/// **Physical layer device identifier register 1, first word** (register 2; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_PHYIDR1")]
pub const PHYSICAL_LAYER_DEVICE_ID_1_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(2).unwrap();

/// **Physical layer device identifier register 2, second word** (register 3; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_PHYIDR2")]
pub const PHYSICAL_LAYER_DEVICE_ID_2_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(3).unwrap();

/// **Autonegotiation advertisement register, the standard's "Auto-Negotiation advertisement"**
/// (register 4; names from `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_ANAR")]
pub const AUTONEGOTIATION_ADVERTISEMENT_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(4).unwrap();

/// **Autonegotiation link partner ability register, the standard's "Auto-Negotiation link partner
/// base page ability"** (register 5; names from `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD).
#[doc(alias = "MII_ANLPAR")]
pub const AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(5).unwrap();

/// **Autonegotiation expansion register, the standard's "Auto-Negotiation expansion"** (register 6;
/// names from `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_ANER")]
pub const AUTONEGOTIATION_EXPANSION_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(6).unwrap();

/// **1000BASE-T control register, the standard's `MASTER-SLAVE control`** (register 9; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD (`MII_100T2CR`), and NetBSD's
/// `sys/dev/mii/mii.h` (`MII_GTCR`)).
#[doc(alias = "MII_100T2CR")]
#[doc(alias = "MII_GTCR")]
pub const CONTROL_1000BASE_T_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(9).unwrap();

/// **1000BASE-T status register, the standard's `MASTER-SLAVE status`** (register 10; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD (`MII_100T2SR`), and NetBSD's
/// `sys/dev/mii/mii.h` (`MII_GTSR`)).
#[doc(alias = "MII_100T2SR")]
#[doc(alias = "MII_GTSR")]
pub const STATUS_1000BASE_T_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(10).unwrap();

/// **Management data input/output (MDIO) manageable device access control register, the standard's
/// `MMD access control`** (register 13; names from `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD).
#[doc(alias = "MII_MMDACR")]
pub const MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(13).unwrap();

/// **Management data input/output (MDIO) manageable device access address and data register, the
/// standard's `MMD access address data`** (register 14; names from `sys/dev/mii/mii.h` of OpenBSD,
/// FreeBSD and NetBSD).
#[doc(alias = "MII_MMDAADR")]
pub const MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(14).unwrap();

/// **Extended status register, the standard's "Extended status"** (register 15; names from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MII_EXTSR")]
pub const EXTENDED_STATUS_REGISTER: ClauseTwentyTwoRegister =
    ClauseTwentyTwoRegister::new(15).unwrap();

/// **Autonegotiation management data input/output (MDIO) manageable device**, the standard's
/// "Auto-Negotiation" device (address 7; name from NetBSD's `sys/dev/mii/mdio.h`).
#[doc(alias = "MDIO_MMD_AN")]
pub const AUTONEGOTIATION_MANAGEABLE_DEVICE: ManageableDeviceAddress =
    ManageableDeviceAddress::new(7).unwrap();

/// **MultiGBASE-T autonegotiation control register 1**, the standard's `MultiGBASE-T AN control 1`
/// (register 32 of the autonegotiation device; name from `sys/dev/mii/mdio.h` of NetBSD 10, which
/// NetBSD's development branch has since renamed).
#[doc(alias = "MDIO_AN_10GTANCTRL")]
pub const AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER: ClauseFortyFiveRegister =
    ClauseFortyFiveRegister::new(32);

mod sealed {
    /// Keeps the set of register types inside this crate.
    pub trait Sealed {}
}

/// **Register value**, the 16 bits of one register of the standard, read as one type for that
/// register. Only this crate implements the trait.
pub trait RegisterValue: Copy + sealed::Sealed {
    /// **Register location**, where the standard puts the register.
    const LOCATION: RegisterLocation;

    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    fn from_bits(bits: u16) -> Self;

    /// **Bits of the value**, the register's word with every bit kept.
    fn to_bits(self) -> u16;
}

/// **Writable register value**, the value of a register that the standard lets a driver write.
pub trait WritableRegisterValue: RegisterValue {}

/// **Register location**, the standard's clause 22 register number, or its clause 45 manageable
/// device and register address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum RegisterLocation {
    /// **Clause 22 register**, a register of the standard's basic register set.
    ClauseTwentyTwo(ClauseTwentyTwoRegister),
    /// **Clause 45 register**, one register of one management data input/output (MDIO) manageable
    /// device.
    ManageableDevice(ManageableDeviceAddress, ClauseFortyFiveRegister),
}

/// `word` with the bits under `mask` taken from `value`.
const fn replace(word: u16, mask: u16, value: u16) -> u16 {
    word ^ ((word ^ value) & mask)
}

/// `word` with the one bit of `mask` set to `value`.
const fn replace_bit(word: u16, mask: u16, value: bool) -> u16 {
    replace(word, mask, if value { mask } else { 0 })
}

/// **Speed selection** field of [`BASIC_MODE_CONTROL_REGISTER`], bits 13 and 6. The names of the values are from
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SpeedSelection {
    /// **10 megabits per second**, the standard's 10 Mb/s: both bits clear (`BMCR_S10`).
    TenMegabitsPerSecond,
    /// **100 megabits per second**, the standard's 100 Mb/s: bit 13 set (`BMCR_S100`).
    HundredMegabitsPerSecond,
    /// **1000 megabits per second**, the standard's 1000 Mb/s: bit 6 set (`BMCR_S1000`).
    ThousandMegabitsPerSecond,
}

impl SpeedSelection {
    /// **Rate in megabits per second**, the number the standard's speed stands for.
    #[must_use]
    pub const fn megabits_per_second(self) -> MegabitsPerSecond {
        match self {
            SpeedSelection::TenMegabitsPerSecond => MegabitsPerSecond::new(10),
            SpeedSelection::HundredMegabitsPerSecond => MegabitsPerSecond::new(100),
            SpeedSelection::ThousandMegabitsPerSecond => MegabitsPerSecond::new(1000),
        }
    }
}

/// **Protocol selector** of [`AUTONEGOTIATION_ADVERTISEMENT_REGISTER`] and
/// [`AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER`], bits 4 to 0. The one value a BSD names is
/// `ANAR_CSMA` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ProtocolSelector {
    /// **IEEE 802.3**, the standard's selector value 1 (`ANAR_CSMA`).
    Ieee802_3,
}

/// **Transmitter test mode** of [`CONTROL_1000BASE_T_REGISTER`], bits 15 to 13. The values 5 to 7 are reserved. The
/// names of the values follow `GTCR_TEST_*` in NetBSD's `sys/dev/mii/mii.h`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TestMode {
    /// **Normal operation**, the standard's value 0 (`GTCR_TEST_NORMAL`).
    Normal,
    /// **Transmit waveform test**, the standard's test mode 1 (`GTCR_TEST_TX_WAVEFORM`).
    TransmitWaveform,
    /// **Transmit jitter test as leader**, the standard's test mode 2 (`GTCR_TEST_TX_JITTER_M`).
    TransmitJitterAsLeader,
    /// **Transmit jitter test as follower**, the standard's test mode 3 (`GTCR_TEST_TX_JITTER_S`).
    TransmitJitterAsFollower,
    /// **Transmitter distortion test**, the standard's test mode 4 (`GTCR_TEST_TX_DISTORTION`).
    TransmitterDistortion,
}

/// **Leader or follower role**, the standard's `MASTER-SLAVE` role. Leader and follower are the
/// alternative terms of IEEE 802.3-2022, Annex K. The bits that carry it are `GTCR_ADV_MS` and
/// `GTSR_MS_RES` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD.
#[doc(alias = "master")]
#[doc(alias = "slave")]
#[doc(alias = "MASTER-SLAVE")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// **Leader**: the bit set.
    Leader,
    /// **Follower**: the bit clear.
    Follower,
}

/// **Port type**, the standard's "Port type" bit of [`CONTROL_1000BASE_T_REGISTER`], bit 10
/// (`GTCR_PORT_TYPE` in
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD). The variant names are the standard's terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PortType {
    /// **Single-port device**, the standard's term: the bit clear.
    SinglePort,
    /// **Multiport device**, the standard's term: the bit set.
    Multiport,
}

/// **Basic mode control register value**, the standard's "Control" register,
/// [`BASIC_MODE_CONTROL_REGISTER`] (`MII_BMCR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::BasicModeControl;
///
/// let control = BasicModeControl::from_bits(0);
/// assert!(!control.is_autonegotiation_enabled());
/// let control = control.with_autonegotiation(true);
/// assert!(control.is_autonegotiation_enabled());
/// assert_eq!(control.to_bits(), 0x1000);
/// ```
#[doc(alias = "Control")]
#[doc(alias = "MII_BMCR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BasicModeControl(u16);

impl BasicModeControl {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Reset in progress** (bit 15; `BMCR_RESET` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "BMCR_RESET")]
    #[must_use]
    pub const fn is_reset_in_progress(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **Reset** (bit 15; `BMCR_RESET` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD): this
    /// value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_RESET")]
    #[must_use]
    pub const fn with_reset(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x8000, value))
    }

    /// **Loopback** (bit 14; `BMCR_LOOP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMCR_LOOP")]
    #[must_use]
    pub const fn is_loopback_enabled(self) -> bool {
        self.0 & 0x4000 != 0
    }

    /// **Loopback** (bit 14; `BMCR_LOOP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_LOOP")]
    #[must_use]
    pub const fn with_loopback(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x4000, value))
    }

    /// **Speed selection**, the least and most significant bits of the speed (bits 13 and 6;
    /// `BMCR_SPEED0` and `BMCR_SPEED1` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD). It
    /// is [`None`] when both bits are set, which the standard reserves.
    #[doc(alias = "BMCR_SPEED0")]
    #[doc(alias = "BMCR_SPEED1")]
    #[must_use]
    pub const fn speed_selection(self) -> Option<SpeedSelection> {
        match self.0 & 0x2040 {
            0x0000 => Some(SpeedSelection::TenMegabitsPerSecond),
            0x2000 => Some(SpeedSelection::HundredMegabitsPerSecond),
            0x0040 => Some(SpeedSelection::ThousandMegabitsPerSecond),
            _ => None,
        }
    }

    /// **Speed selection** (bits 13 and 6; `BMCR_SPEED0` and `BMCR_SPEED1` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD): this value with the speed replaced and every other bit as
    /// found.
    #[doc(alias = "BMCR_SPEED0")]
    #[doc(alias = "BMCR_SPEED1")]
    #[must_use]
    pub const fn with_speed_selection(self, value: SpeedSelection) -> Self {
        let bits = match value {
            SpeedSelection::TenMegabitsPerSecond => 0x0000,
            SpeedSelection::HundredMegabitsPerSecond => 0x2000,
            SpeedSelection::ThousandMegabitsPerSecond => 0x0040,
        };
        Self(replace(self.0, 0x2040, bits))
    }

    /// **Autonegotiation enable** (bit 12; `BMCR_AUTOEN` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD).
    #[doc(alias = "BMCR_AUTOEN")]
    #[must_use]
    pub const fn is_autonegotiation_enabled(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **Autonegotiation enable** (bit 12; `BMCR_AUTOEN` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_AUTOEN")]
    #[must_use]
    pub const fn with_autonegotiation(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x1000, value))
    }

    /// **Power down** (bit 11; `BMCR_PDOWN` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMCR_PDOWN")]
    #[must_use]
    pub const fn is_powered_down(self) -> bool {
        self.0 & 0x0800 != 0
    }

    /// **Power down** (bit 11; `BMCR_PDOWN` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_PDOWN")]
    #[must_use]
    pub const fn with_power_down(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0800, value))
    }

    /// **Isolation** (bit 10; `BMCR_ISO` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMCR_ISO")]
    #[must_use]
    pub const fn is_isolated(self) -> bool {
        self.0 & 0x0400 != 0
    }

    /// **Isolation** (bit 10; `BMCR_ISO` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_ISO")]
    #[must_use]
    pub const fn with_isolation(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0400, value))
    }

    /// **Autonegotiation restart** (bit 9; `BMCR_STARTNEG` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD).
    #[doc(alias = "BMCR_STARTNEG")]
    #[must_use]
    pub const fn is_autonegotiation_restart_in_progress(self) -> bool {
        self.0 & 0x0200 != 0
    }

    /// **Autonegotiation restart** (bit 9; `BMCR_STARTNEG` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_STARTNEG")]
    #[must_use]
    pub const fn with_autonegotiation_restart(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0200, value))
    }

    /// **Full duplex** (bit 8; `BMCR_FDX` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMCR_FDX")]
    #[must_use]
    pub const fn is_full_duplex(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **Full duplex** (bit 8; `BMCR_FDX` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_FDX")]
    #[must_use]
    pub const fn with_full_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0100, value))
    }

    /// **Collision test** (bit 7; `BMCR_CTEST` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "BMCR_CTEST")]
    #[must_use]
    pub const fn is_collision_test_enabled(self) -> bool {
        self.0 & 0x0080 != 0
    }

    /// **Collision test** (bit 7; `BMCR_CTEST` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_CTEST")]
    #[must_use]
    pub const fn with_collision_test(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0080, value))
    }

    /// **Unidirectional transmission** (bit 5; `BMCR_UNIDIR` in NetBSD's `sys/dev/mii/mii.h`).
    #[doc(alias = "BMCR_UNIDIR")]
    #[must_use]
    pub const fn is_unidirectional_enabled(self) -> bool {
        self.0 & 0x0020 != 0
    }

    /// **Unidirectional transmission** (bit 5; `BMCR_UNIDIR` in NetBSD's `sys/dev/mii/mii.h`): this
    /// value with the bit set to `value` and every other bit as found.
    #[doc(alias = "BMCR_UNIDIR")]
    #[must_use]
    pub const fn with_unidirectional(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0020, value))
    }
}

impl sealed::Sealed for BasicModeControl {}

impl RegisterValue for BasicModeControl {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(BASIC_MODE_CONTROL_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

impl WritableRegisterValue for BasicModeControl {}

/// **Basic mode status register value**, the standard's "Status" register,
/// [`BASIC_MODE_STATUS_REGISTER`] (`MII_BMSR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::BasicModeStatus;
///
/// let status = BasicModeStatus::from_bits(0x7924);
/// assert!(status.is_autonegotiation_complete());
/// assert!(status.has_link_stayed_up_since_last_read());
/// assert_eq!(status.to_bits(), 0x7924);
/// ```
#[doc(alias = "Status")]
#[doc(alias = "MII_BMSR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BasicModeStatus(u16);

impl BasicModeStatus {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the register's word with every bit kept.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **100BASE-T4 support** (bit 15; `BMSR_100T4` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "BMSR_100T4")]
    #[must_use]
    pub const fn supports_100base_t4(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **100BASE-X full duplex support** (bit 14; `BMSR_100TXFDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_100TXFDX")]
    #[must_use]
    pub const fn supports_100base_x_full_duplex(self) -> bool {
        self.0 & 0x4000 != 0
    }

    /// **100BASE-X half duplex support** (bit 13; `BMSR_100TXHDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_100TXHDX")]
    #[must_use]
    pub const fn supports_100base_x_half_duplex(self) -> bool {
        self.0 & 0x2000 != 0
    }

    /// **10 megabits per second full duplex support** (bit 12; `BMSR_10TFDX` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_10TFDX")]
    #[must_use]
    pub const fn supports_10_megabits_per_second_full_duplex(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **10 megabits per second half duplex support** (bit 11; `BMSR_10THDX` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_10THDX")]
    #[must_use]
    pub const fn supports_10_megabits_per_second_half_duplex(self) -> bool {
        self.0 & 0x0800 != 0
    }

    /// **100BASE-T2 full duplex support** (bit 10; `BMSR_100T2FDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_100T2FDX")]
    #[must_use]
    pub const fn supports_100base_t2_full_duplex(self) -> bool {
        self.0 & 0x0400 != 0
    }

    /// **100BASE-T2 half duplex support** (bit 9; `BMSR_100T2HDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_100T2HDX")]
    #[must_use]
    pub const fn supports_100base_t2_half_duplex(self) -> bool {
        self.0 & 0x0200 != 0
    }

    /// **Extended status support, which is [`EXTENDED_STATUS_REGISTER`]** (bit 8; `BMSR_EXTSTAT` in
    /// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_EXTSTAT")]
    #[must_use]
    pub const fn supports_extended_status(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **Unidirectional support** (bit 7; `BMSR_UNIDIR` in NetBSD's `sys/dev/mii/mii.h`).
    #[doc(alias = "BMSR_UNIDIR")]
    #[must_use]
    pub const fn supports_unidirectional(self) -> bool {
        self.0 & 0x0080 != 0
    }

    /// **Management frame preamble suppression support** (bit 6; `BMSR_MFPS` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_MFPS")]
    #[must_use]
    pub const fn supports_management_frame_preamble_suppression(self) -> bool {
        self.0 & 0x0040 != 0
    }

    /// **Autonegotiation complete** (bit 5; `BMSR_ACOMP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD).
    #[doc(alias = "BMSR_ACOMP")]
    #[must_use]
    pub const fn is_autonegotiation_complete(self) -> bool {
        self.0 & 0x0020 != 0
    }

    /// **Remote fault** (bit 4; `BMSR_RFAULT` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD). Latches high (LH): once set, it stays set until a read.
    #[doc(alias = "BMSR_RFAULT")]
    #[must_use]
    pub const fn has_remote_fault(self) -> bool {
        self.0 & 0x0010 != 0
    }

    /// **Autonegotiation support** (bit 3; `BMSR_ANEG` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD).
    #[doc(alias = "BMSR_ANEG")]
    #[must_use]
    pub const fn supports_autonegotiation(self) -> bool {
        self.0 & 0x0008 != 0
    }

    /// **Link up since the last read** (bit 2; `BMSR_LINK` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). Latches low (LL): once clear, it stays clear until a read.
    #[doc(alias = "BMSR_LINK")]
    #[must_use]
    pub const fn has_link_stayed_up_since_last_read(self) -> bool {
        self.0 & 0x0004 != 0
    }

    /// **Jabber detected** (bit 1; `BMSR_JABBER` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD). Latches high (LH): once set, it stays set until a read.
    #[doc(alias = "BMSR_JABBER")]
    #[must_use]
    pub const fn has_jabber_detected(self) -> bool {
        self.0 & 0x0002 != 0
    }

    /// **Extended register capability support** (bit 0; `BMSR_EXTCAP` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "BMSR_EXTCAP")]
    #[must_use]
    pub const fn supports_extended_capabilities(self) -> bool {
        self.0 & 0x0001 != 0
    }
}

impl sealed::Sealed for BasicModeStatus {}

impl RegisterValue for BasicModeStatus {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(BASIC_MODE_STATUS_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

/// **Physical layer device identifier register 1 value**, the first word of the identifier,
/// [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`] (`MII_PHYIDR1` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD). It is read only, and
/// [`PhysicalLayerDeviceId`] is the two words together.
#[doc(alias = "MII_PHYIDR1")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PhysicalLayerDeviceIdRegister1(u16);

impl sealed::Sealed for PhysicalLayerDeviceIdRegister1 {}

impl RegisterValue for PhysicalLayerDeviceIdRegister1 {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(PHYSICAL_LAYER_DEVICE_ID_1_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    fn to_bits(self) -> u16 {
        self.0
    }
}

/// **Physical layer device identifier register 2 value**, the second word of the identifier,
/// [`PHYSICAL_LAYER_DEVICE_ID_2_REGISTER`] (`MII_PHYIDR2` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD). It is read only, and
/// [`PhysicalLayerDeviceId`] is the two words together.
#[doc(alias = "MII_PHYIDR2")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct PhysicalLayerDeviceIdRegister2(u16);

impl sealed::Sealed for PhysicalLayerDeviceIdRegister2 {}

impl RegisterValue for PhysicalLayerDeviceIdRegister2 {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(PHYSICAL_LAYER_DEVICE_ID_2_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    fn to_bits(self) -> u16 {
        self.0
    }
}

/// **Autonegotiation advertisement register value**, the standard's "Auto-Negotiation
/// advertisement" register, [`AUTONEGOTIATION_ADVERTISEMENT_REGISTER`] (`MII_ANAR` in
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
///
/// It decodes the twisted-pair base page of clause 28 only.
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::AutonegotiationAdvertisement;
///
/// let advertisement =
///     AutonegotiationAdvertisement::from_bits(0).with_100base_tx_full_duplex(true);
/// assert!(advertisement.advertises_100base_tx_full_duplex());
/// ```
#[doc(alias = "Auto-Negotiation advertisement")]
#[doc(alias = "MII_ANAR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutonegotiationAdvertisement(u16);

impl AutonegotiationAdvertisement {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Next page** (bit 15; `ANAR_NP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "ANAR_NP")]
    #[must_use]
    pub const fn advertises_next_page(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **Next page** (bit 15; `ANAR_NP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_NP")]
    #[must_use]
    pub const fn with_next_page(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x8000, value))
    }

    /// **Remote fault** (bit 13; `ANAR_RF` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "ANAR_RF")]
    #[must_use]
    pub const fn advertises_remote_fault(self) -> bool {
        self.0 & 0x2000 != 0
    }

    /// **Remote fault** (bit 13; `ANAR_RF` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_RF")]
    #[must_use]
    pub const fn with_remote_fault(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x2000, value))
    }

    /// **Extended next page** (bit 12; `ANAR_XNP` in NetBSD's `sys/dev/mii/mii.h`).
    #[doc(alias = "ANAR_XNP")]
    #[must_use]
    pub const fn advertises_extended_next_page(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **Extended next page** (bit 12; `ANAR_XNP` in NetBSD's `sys/dev/mii/mii.h`): this value with
    /// the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_XNP")]
    #[must_use]
    pub const fn with_extended_next_page(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x1000, value))
    }

    /// **Asymmetric pause** (bit 11; `ANAR_PAUSE_ASYM` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD).
    #[doc(alias = "ANAR_PAUSE_ASYM")]
    #[must_use]
    pub const fn advertises_asymmetric_pause(self) -> bool {
        self.0 & 0x0800 != 0
    }

    /// **Asymmetric pause** (bit 11; `ANAR_PAUSE_ASYM` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_PAUSE_ASYM")]
    #[must_use]
    pub const fn with_asymmetric_pause(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0800, value))
    }

    /// **Pause** (bit 10; `ANAR_FC` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "ANAR_FC")]
    #[must_use]
    pub const fn advertises_pause(self) -> bool {
        self.0 & 0x0400 != 0
    }

    /// **Pause** (bit 10; `ANAR_FC` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD): this
    /// value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_FC")]
    #[must_use]
    pub const fn with_pause(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0400, value))
    }

    /// **100BASE-T4** (bit 9; `ANAR_T4` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "ANAR_T4")]
    #[must_use]
    pub const fn advertises_100base_t4(self) -> bool {
        self.0 & 0x0200 != 0
    }

    /// **100BASE-T4** (bit 9; `ANAR_T4` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD):
    /// this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_T4")]
    #[must_use]
    pub const fn with_100base_t4(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0200, value))
    }

    /// **`100BASE-TX` full duplex** (bit 8; `ANAR_TX_FD` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). (`advertises_100base_tx_full_duplex`, IEEE 802.3)
    #[doc(alias = "ANAR_TX_FD")]
    #[must_use]
    pub const fn advertises_100base_tx_full_duplex(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **`100BASE-TX` full duplex** (bit 8; `ANAR_TX_FD` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the bit set to `value` and every other bit as found.
    /// (`with_100base_tx_full_duplex`, IEEE 802.3)
    #[doc(alias = "ANAR_TX_FD")]
    #[must_use]
    pub const fn with_100base_tx_full_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0100, value))
    }

    /// **`100BASE-TX` half duplex** (bit 7; `ANAR_TX` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). (`advertises_100base_tx_half_duplex`, IEEE 802.3)
    #[doc(alias = "ANAR_TX")]
    #[must_use]
    pub const fn advertises_100base_tx_half_duplex(self) -> bool {
        self.0 & 0x0080 != 0
    }

    /// **`100BASE-TX` half duplex** (bit 7; `ANAR_TX` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the bit set to `value` and every other bit as found.
    /// (`with_100base_tx_half_duplex`, IEEE 802.3)
    #[doc(alias = "ANAR_TX")]
    #[must_use]
    pub const fn with_100base_tx_half_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0080, value))
    }

    /// **10BASE-T full duplex** (bit 6; `ANAR_10_FD` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "ANAR_10_FD")]
    #[must_use]
    pub const fn advertises_10base_t_full_duplex(self) -> bool {
        self.0 & 0x0040 != 0
    }

    /// **10BASE-T full duplex** (bit 6; `ANAR_10_FD` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_10_FD")]
    #[must_use]
    pub const fn with_10base_t_full_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0040, value))
    }

    /// **10BASE-T half duplex** (bit 5; `ANAR_10` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "ANAR_10")]
    #[must_use]
    pub const fn advertises_10base_t_half_duplex(self) -> bool {
        self.0 & 0x0020 != 0
    }

    /// **10BASE-T half duplex** (bit 5; `ANAR_10` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "ANAR_10")]
    #[must_use]
    pub const fn with_10base_t_half_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0020, value))
    }

    /// **Protocol selector** (bits 4 to 0; `ANAR_CSMA` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). It is [`None`] for every value but 1.
    #[doc(alias = "ANAR_CSMA")]
    #[must_use]
    pub const fn protocol_selector(self) -> Option<ProtocolSelector> {
        match self.0 & 0x001f {
            0x0001 => Some(ProtocolSelector::Ieee802_3),
            _ => None,
        }
    }

    /// **Protocol selector** (bits 4 to 0; `ANAR_CSMA` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the selector replaced and every other bit as found.
    #[doc(alias = "ANAR_CSMA")]
    #[must_use]
    pub const fn with_protocol_selector(self, value: ProtocolSelector) -> Self {
        let bits = match value {
            ProtocolSelector::Ieee802_3 => 0x0001,
        };
        Self(replace(self.0, 0x001f, bits))
    }
}

impl sealed::Sealed for AutonegotiationAdvertisement {}

impl RegisterValue for AutonegotiationAdvertisement {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(AUTONEGOTIATION_ADVERTISEMENT_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

impl WritableRegisterValue for AutonegotiationAdvertisement {}

/// **Autonegotiation link partner ability register value**, the standard's "Auto-Negotiation link
/// partner base page ability" register, [`AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER`]
/// (`MII_ANLPAR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
///
/// It decodes the twisted-pair base page of clause 28 only.
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::AutonegotiationLinkPartnerAbility;
///
/// let partner = AutonegotiationLinkPartnerAbility::from_bits(0x01e1);
/// assert!(partner.link_partner_supports_100base_tx_full_duplex());
/// ```
#[doc(alias = "Auto-Negotiation link partner base page ability")]
#[doc(alias = "MII_ANLPAR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutonegotiationLinkPartnerAbility(u16);

impl AutonegotiationLinkPartnerAbility {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the register's word with every bit kept.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Link partner next page** (bit 15; `ANLPAR_NP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). (`link_partner_supports_next_page`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_NP")]
    #[must_use]
    pub const fn link_partner_supports_next_page(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **Link partner acknowledgement** (bit 14; `ANLPAR_ACK` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). (`link_partner_acknowledges_page`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_ACK")]
    #[must_use]
    pub const fn link_partner_acknowledges_page(self) -> bool {
        self.0 & 0x4000 != 0
    }

    /// **Link partner remote fault** (bit 13; `ANLPAR_RF` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). (`link_partner_reports_remote_fault`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_RF")]
    #[must_use]
    pub const fn link_partner_reports_remote_fault(self) -> bool {
        self.0 & 0x2000 != 0
    }

    /// **Link partner extended next page** (bit 12; `ANLPAR_XNP` in NetBSD's `sys/dev/mii/mii.h`).
    /// (`link_partner_supports_extended_next_page`, NetBSD's `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_XNP")]
    #[must_use]
    pub const fn link_partner_supports_extended_next_page(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **Link partner asymmetric pause** (bit 11; `ANLPAR_PAUSE_ASYM` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_asymmetric_pause`,
    /// `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_PAUSE_ASYM")]
    #[must_use]
    pub const fn link_partner_supports_asymmetric_pause(self) -> bool {
        self.0 & 0x0800 != 0
    }

    /// **Link partner pause** (bit 10; `ANLPAR_FC` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD). (`link_partner_supports_pause`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_FC")]
    #[must_use]
    pub const fn link_partner_supports_pause(self) -> bool {
        self.0 & 0x0400 != 0
    }

    /// **Link partner 100BASE-T4** (bit 9; `ANLPAR_T4` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). (`link_partner_supports_100base_t4`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_T4")]
    #[must_use]
    pub const fn link_partner_supports_100base_t4(self) -> bool {
        self.0 & 0x0200 != 0
    }

    /// **Link partner `100BASE-TX` full duplex** (bit 8; `ANLPAR_TX_FD` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_100base_tx_full_duplex`, IEEE 802.3)
    #[doc(alias = "ANLPAR_TX_FD")]
    #[must_use]
    pub const fn link_partner_supports_100base_tx_full_duplex(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **Link partner `100BASE-TX` half duplex** (bit 7; `ANLPAR_TX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_100base_tx_half_duplex`, IEEE 802.3)
    #[doc(alias = "ANLPAR_TX")]
    #[must_use]
    pub const fn link_partner_supports_100base_tx_half_duplex(self) -> bool {
        self.0 & 0x0080 != 0
    }

    /// **Link partner 10BASE-T full duplex** (bit 6; `ANLPAR_10_FD` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_10base_t_full_duplex`,
    /// `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_10_FD")]
    #[must_use]
    pub const fn link_partner_supports_10base_t_full_duplex(self) -> bool {
        self.0 & 0x0040 != 0
    }

    /// **Link partner 10BASE-T half duplex** (bit 5; `ANLPAR_10` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). (`link_partner_supports_10base_t_half_duplex`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANLPAR_10")]
    #[must_use]
    pub const fn link_partner_supports_10base_t_half_duplex(self) -> bool {
        self.0 & 0x0020 != 0
    }

    /// **Protocol selector** (bits 4 to 0; `ANLPAR_CSMA` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). It is [`None`] for every value but 1.
    #[doc(alias = "ANLPAR_CSMA")]
    #[must_use]
    pub const fn protocol_selector(self) -> Option<ProtocolSelector> {
        match self.0 & 0x001f {
            0x0001 => Some(ProtocolSelector::Ieee802_3),
            _ => None,
        }
    }
}

impl sealed::Sealed for AutonegotiationLinkPartnerAbility {}

impl RegisterValue for AutonegotiationLinkPartnerAbility {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

/// **Autonegotiation expansion register value**, the standard's "Auto-Negotiation expansion"
/// register, [`AUTONEGOTIATION_EXPANSION_REGISTER`] (`MII_ANER` in `sys/dev/mii/mii.h` of OpenBSD,
/// FreeBSD and NetBSD).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::AutonegotiationExpansion;
///
/// let expansion = AutonegotiationExpansion::from_bits(0x0001);
/// assert!(expansion.link_partner_supports_autonegotiation());
/// assert_eq!(expansion.to_bits(), 0x0001);
/// ```
#[doc(alias = "Auto-Negotiation expansion")]
#[doc(alias = "MII_ANER")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutonegotiationExpansion(u16);

impl AutonegotiationExpansion {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the register's word with every bit kept.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Next page storage location support** (bit 6; `ANER_RNPLA` in NetBSD's
    /// `sys/dev/mii/mii.h`).
    #[doc(alias = "ANER_RNPLA")]
    #[must_use]
    pub const fn supports_next_page_storage_location(self) -> bool {
        self.0 & 0x0040 != 0
    }

    /// **Received next page in register 8** (bit 5; `ANER_RNPSL` in NetBSD's `sys/dev/mii/mii.h`).
    #[doc(alias = "ANER_RNPSL")]
    #[must_use]
    pub const fn is_received_next_page_in_register_8(self) -> bool {
        self.0 & 0x0020 != 0
    }

    /// **Parallel detection fault** (bit 4; `ANER_MLF` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). Latches high (LH): once set, it stays set until a read.
    #[doc(alias = "ANER_MLF")]
    #[must_use]
    pub const fn has_parallel_detection_fault(self) -> bool {
        self.0 & 0x0010 != 0
    }

    /// **Link partner next page support** (bit 3; `ANER_LPNP` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). (`link_partner_supports_next_page`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANER_LPNP")]
    #[must_use]
    pub const fn link_partner_supports_next_page(self) -> bool {
        self.0 & 0x0008 != 0
    }

    /// **Next page support** (bit 2; `ANER_NP` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "ANER_NP")]
    #[must_use]
    pub const fn supports_next_page(self) -> bool {
        self.0 & 0x0004 != 0
    }

    /// **Page received** (bit 1; `ANER_PAGE_RX` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD). Latches high (LH): once set, it stays set until a read.
    #[doc(alias = "ANER_PAGE_RX")]
    #[must_use]
    pub const fn has_page_received(self) -> bool {
        self.0 & 0x0002 != 0
    }

    /// **Link partner autonegotiation support** (bit 0; `ANER_LPAN` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_autonegotiation`, `sys/dev/mii/mii.h`)
    #[doc(alias = "ANER_LPAN")]
    #[must_use]
    pub const fn link_partner_supports_autonegotiation(self) -> bool {
        self.0 & 0x0001 != 0
    }
}

impl sealed::Sealed for AutonegotiationExpansion {}

impl RegisterValue for AutonegotiationExpansion {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(AUTONEGOTIATION_EXPANSION_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

/// **1000BASE-T control register value**, the standard's `MASTER-SLAVE control` register,
/// [`CONTROL_1000BASE_T_REGISTER`] (`MII_100T2CR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD; `MII_GTCR` in NetBSD's `sys/dev/mii/mii.h`).
///
/// It decodes the 1000BASE-T layout only, not the 100BASE-T2 one.
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::Control1000BaseT;
///
/// let control = Control1000BaseT::from_bits(0).with_1000base_t_full_duplex(true);
/// assert!(control.advertises_1000base_t_full_duplex());
/// ```
#[doc(alias = "MASTER-SLAVE control")]
#[doc(alias = "MII_100T2CR")]
#[doc(alias = "MII_GTCR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Control1000BaseT(u16);

impl Control1000BaseT {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Test mode** (bits 15 to 13; `GTCR_TEST_MASK` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD). It is [`None`] for the reserved values 5 to 7.
    #[doc(alias = "GTCR_TEST_MASK")]
    #[must_use]
    pub const fn test_mode(self) -> Option<TestMode> {
        match self.0 & 0xe000 {
            0x0000 => Some(TestMode::Normal),
            0x2000 => Some(TestMode::TransmitWaveform),
            0x4000 => Some(TestMode::TransmitJitterAsLeader),
            0x6000 => Some(TestMode::TransmitJitterAsFollower),
            0x8000 => Some(TestMode::TransmitterDistortion),
            _ => None,
        }
    }

    /// **Test mode** (bits 15 to 13; `GTCR_TEST_MASK` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD): this value with the test mode replaced and every other bit as found.
    #[doc(alias = "GTCR_TEST_MASK")]
    #[must_use]
    pub const fn with_test_mode(self, value: TestMode) -> Self {
        let bits = match value {
            TestMode::Normal => 0x0000,
            TestMode::TransmitWaveform => 0x2000,
            TestMode::TransmitJitterAsLeader => 0x4000,
            TestMode::TransmitJitterAsFollower => 0x6000,
            TestMode::TransmitterDistortion => 0x8000,
        };
        Self(replace(self.0, 0xe000, bits))
    }

    /// **Manual leader or follower configuration, the standard's
    /// `MASTER-SLAVE Manual Config Enable`** (bit 12; `GTCR_MAN_MS` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "GTCR_MAN_MS")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE Manual Config Enable")]
    #[must_use]
    pub const fn is_manual_leader_follower_enabled(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **Manual leader or follower configuration, the standard's
    /// `MASTER-SLAVE Manual Config Enable`** (bit 12; `GTCR_MAN_MS` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD): this value with the bit set to `value` and every other bit as
    /// found.
    #[doc(alias = "GTCR_MAN_MS")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE Manual Config Enable")]
    #[must_use]
    pub const fn with_manual_leader_follower(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x1000, value))
    }

    /// **Manual leader or follower role**, the standard's `MASTER-SLAVE Config Value` (bit 11;
    /// `GTCR_ADV_MS` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "GTCR_ADV_MS")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE Config Value")]
    #[must_use]
    pub const fn manual_leader_follower_role(self) -> Role {
        if self.0 & 0x0800 != 0 {
            Role::Leader
        } else {
            Role::Follower
        }
    }

    /// **Manual leader or follower role**, the standard's `MASTER-SLAVE Config Value` (bit 11;
    /// `GTCR_ADV_MS` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD): this value with the
    /// role replaced and every other bit as found.
    #[doc(alias = "GTCR_ADV_MS")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE Config Value")]
    #[must_use]
    pub const fn with_manual_leader_follower_role(self, value: Role) -> Self {
        let bits = match value {
            Role::Leader => 0x0800,
            Role::Follower => 0x0000,
        };
        Self(replace(self.0, 0x0800, bits))
    }

    /// **Port type**, the standard's "Port type" (bit 10; `GTCR_PORT_TYPE` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "GTCR_PORT_TYPE")]
    #[must_use]
    pub const fn port_type(self) -> PortType {
        if self.0 & 0x0400 != 0 {
            PortType::Multiport
        } else {
            PortType::SinglePort
        }
    }

    /// **Port type**, the standard's "Port type" (bit 10; `GTCR_PORT_TYPE` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD): this value with the port type replaced and every other bit
    /// as found.
    #[doc(alias = "GTCR_PORT_TYPE")]
    #[must_use]
    pub const fn with_port_type(self, value: PortType) -> Self {
        let bits = match value {
            PortType::SinglePort => 0x0000,
            PortType::Multiport => 0x0400,
        };
        Self(replace(self.0, 0x0400, bits))
    }

    /// **1000BASE-T full duplex** (bit 9; `GTCR_ADV_1000TFDX` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD).
    #[doc(alias = "GTCR_ADV_1000TFDX")]
    #[must_use]
    pub const fn advertises_1000base_t_full_duplex(self) -> bool {
        self.0 & 0x0200 != 0
    }

    /// **1000BASE-T full duplex** (bit 9; `GTCR_ADV_1000TFDX` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "GTCR_ADV_1000TFDX")]
    #[must_use]
    pub const fn with_1000base_t_full_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0200, value))
    }

    /// **1000BASE-T half duplex** (bit 8; `GTCR_ADV_1000THDX` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD).
    #[doc(alias = "GTCR_ADV_1000THDX")]
    #[must_use]
    pub const fn advertises_1000base_t_half_duplex(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **1000BASE-T half duplex** (bit 8; `GTCR_ADV_1000THDX` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD): this value with the bit set to `value` and every other bit as found.
    #[doc(alias = "GTCR_ADV_1000THDX")]
    #[must_use]
    pub const fn with_1000base_t_half_duplex(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0100, value))
    }
}

impl sealed::Sealed for Control1000BaseT {}

impl RegisterValue for Control1000BaseT {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(CONTROL_1000BASE_T_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

impl WritableRegisterValue for Control1000BaseT {}

/// **1000BASE-T status register value**, the standard's `MASTER-SLAVE status` register,
/// [`STATUS_1000BASE_T_REGISTER`] (`MII_100T2SR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD; `MII_GTSR` in NetBSD's `sys/dev/mii/mii.h`).
///
/// It decodes the 1000BASE-T layout only, not the 100BASE-T2 one.
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::Status1000BaseT;
///
/// let status = Status1000BaseT::from_bits(0x0c00);
/// assert!(status.link_partner_supports_1000base_t_full_duplex());
/// assert!(status.link_partner_supports_1000base_t_half_duplex());
/// ```
#[doc(alias = "MASTER-SLAVE status")]
#[doc(alias = "MII_100T2SR")]
#[doc(alias = "MII_GTSR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Status1000BaseT(u16);

impl Status1000BaseT {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the register's word with every bit kept.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Leader or follower configuration fault, the standard's
    /// `MASTER-SLAVE configuration fault`** (bit 15; `GTSR_MAN_MS_FLT` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD). Latches high (LH) and is read clear (RC): a read clears it.
    #[doc(alias = "GTSR_MAN_MS_FLT")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE configuration fault")]
    #[must_use]
    pub const fn has_leader_follower_configuration_fault(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **Leader or follower resolution**, the standard's `MASTER-SLAVE configuration resolution`
    /// (bit 14; `GTSR_MS_RES` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "GTSR_MS_RES")]
    #[doc(alias = "master")]
    #[doc(alias = "slave")]
    #[doc(alias = "MASTER-SLAVE configuration resolution")]
    #[must_use]
    pub const fn leader_follower_resolution(self) -> Role {
        if self.0 & 0x4000 != 0 {
            Role::Leader
        } else {
            Role::Follower
        }
    }

    /// **Local receiver status** (bit 13; `GTSR_LRS` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
    /// NetBSD).
    #[doc(alias = "GTSR_LRS")]
    #[must_use]
    pub const fn is_local_receiver_ok(self) -> bool {
        self.0 & 0x2000 != 0
    }

    /// **Remote receiver status** (bit 12; `GTSR_RRS` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD
    /// and NetBSD).
    #[doc(alias = "GTSR_RRS")]
    #[must_use]
    pub const fn is_remote_receiver_ok(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **Link partner 1000BASE-T full duplex** (bit 11; `GTSR_LP_1000TFDX` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_1000base_t_full_duplex`,
    /// `sys/dev/mii/mii.h`)
    #[doc(alias = "GTSR_LP_1000TFDX")]
    #[must_use]
    pub const fn link_partner_supports_1000base_t_full_duplex(self) -> bool {
        self.0 & 0x0800 != 0
    }

    /// **Link partner 1000BASE-T half duplex** (bit 10; `GTSR_LP_1000THDX` in `sys/dev/mii/mii.h`
    /// of OpenBSD, FreeBSD and NetBSD). (`link_partner_supports_1000base_t_half_duplex`,
    /// `sys/dev/mii/mii.h`)
    #[doc(alias = "GTSR_LP_1000THDX")]
    #[must_use]
    pub const fn link_partner_supports_1000base_t_half_duplex(self) -> bool {
        self.0 & 0x0400 != 0
    }

    /// **Idle error count** (bits 7 to 0; `GTSR_IDLE_ERR` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD). Is read clear (RC): a read clears it.
    #[doc(alias = "GTSR_IDLE_ERR")]
    #[must_use]
    pub const fn idle_error_count(self) -> u8 {
        (self.0 & 0x00ff) as u8
    }
}

impl sealed::Sealed for Status1000BaseT {}

impl RegisterValue for Status1000BaseT {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(STATUS_1000BASE_T_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

/// **Extended status register value**, the standard's "Extended status" register,
/// [`EXTENDED_STATUS_REGISTER`] (`MII_EXTSR` in `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and
/// NetBSD).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::ExtendedStatus;
///
/// let extended = ExtendedStatus::from_bits(0x3000);
/// assert!(extended.supports_1000base_t_full_duplex());
/// assert!(extended.supports_1000base_t_half_duplex());
/// assert!(!extended.supports_1000base_x_full_duplex());
/// ```
#[doc(alias = "Extended status")]
#[doc(alias = "MII_EXTSR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ExtendedStatus(u16);

impl ExtendedStatus {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the register's word with every bit kept.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **1000BASE-X full duplex support** (bit 15; `EXTSR_1000XFDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "EXTSR_1000XFDX")]
    #[must_use]
    pub const fn supports_1000base_x_full_duplex(self) -> bool {
        self.0 & 0x8000 != 0
    }

    /// **1000BASE-X half duplex support** (bit 14; `EXTSR_1000XHDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "EXTSR_1000XHDX")]
    #[must_use]
    pub const fn supports_1000base_x_half_duplex(self) -> bool {
        self.0 & 0x4000 != 0
    }

    /// **1000BASE-T full duplex support** (bit 13; `EXTSR_1000TFDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "EXTSR_1000TFDX")]
    #[must_use]
    pub const fn supports_1000base_t_full_duplex(self) -> bool {
        self.0 & 0x2000 != 0
    }

    /// **1000BASE-T half duplex support** (bit 12; `EXTSR_1000THDX` in `sys/dev/mii/mii.h` of
    /// OpenBSD, FreeBSD and NetBSD).
    #[doc(alias = "EXTSR_1000THDX")]
    #[must_use]
    pub const fn supports_1000base_t_half_duplex(self) -> bool {
        self.0 & 0x1000 != 0
    }
}

impl sealed::Sealed for ExtendedStatus {}

impl RegisterValue for ExtendedStatus {
    const LOCATION: RegisterLocation = RegisterLocation::ClauseTwentyTwo(EXTENDED_STATUS_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

/// **MultiGBASE-T autonegotiation control 1 register value**, the standard's
/// `MultiGBASE-T AN control 1` register,
/// [`AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER`] of the
/// [`AUTONEGOTIATION_MANAGEABLE_DEVICE`] (`MDIO_AN_10GTANCTRL` in `sys/dev/mii/mdio.h` of NetBSD
/// 10, which NetBSD's development branch has since renamed).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::AutonegotiationControl1MultiGBaseT;
///
/// let control = AutonegotiationControl1MultiGBaseT::from_bits(0).with_10gbase_t(true);
/// assert!(control.advertises_10gbase_t());
/// assert_eq!(control.to_bits(), 0x1000);
/// ```
#[doc(alias = "MultiGBASE-T AN control 1")]
#[doc(alias = "MDIO_AN_10GTANCTRL")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AutonegotiationControl1MultiGBaseT(u16);

impl AutonegotiationControl1MultiGBaseT {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved and vendor
    /// bits included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **10GBASE-T** (bit 12; `IXGBE_MII_10GBASE_T_ADVERTISE` in OpenBSD's
    /// `sys/dev/pci/ixgbe_type.h`).
    #[must_use]
    pub const fn advertises_10gbase_t(self) -> bool {
        self.0 & 0x1000 != 0
    }

    /// **10GBASE-T** (bit 12; `IXGBE_MII_10GBASE_T_ADVERTISE` in OpenBSD's
    /// `sys/dev/pci/ixgbe_type.h`): this value with the bit set to `value` and every other bit as
    /// found.
    #[must_use]
    pub const fn with_10gbase_t(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x1000, value))
    }

    /// **5GBASE-T** (bit 8; the register map that IEEE P802.3bq and P802.3bz adopted for Table
    /// 45-207, <https://www.ieee802.org/3/bq/public/sep15/zimmerman_3bq_03_0915.pdf>).
    #[must_use]
    pub const fn advertises_5gbase_t(self) -> bool {
        self.0 & 0x0100 != 0
    }

    /// **5GBASE-T** (bit 8; the register map that IEEE P802.3bq and P802.3bz adopted for Table
    /// 45-207, <https://www.ieee802.org/3/bq/public/sep15/zimmerman_3bq_03_0915.pdf>): this value
    /// with the bit set to `value` and every other bit as found.
    #[must_use]
    pub const fn with_5gbase_t(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0100, value))
    }

    /// **2.5GBASE-T** (bit 7; `CR_2500T_FD_CAPS` in OpenBSD's `sys/dev/pci/igc_defines.h`).
    #[must_use]
    pub const fn advertises_2_5gbase_t(self) -> bool {
        self.0 & 0x0080 != 0
    }

    /// **2.5GBASE-T** (bit 7; `CR_2500T_FD_CAPS` in OpenBSD's `sys/dev/pci/igc_defines.h`): this
    /// value with the bit set to `value` and every other bit as found.
    #[must_use]
    pub const fn with_2_5gbase_t(self, value: bool) -> Self {
        Self(replace_bit(self.0, 0x0080, value))
    }
}

impl sealed::Sealed for AutonegotiationControl1MultiGBaseT {}

impl RegisterValue for AutonegotiationControl1MultiGBaseT {
    const LOCATION: RegisterLocation = RegisterLocation::ManageableDevice(
        AUTONEGOTIATION_MANAGEABLE_DEVICE,
        AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER,
    );

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

impl WritableRegisterValue for AutonegotiationControl1MultiGBaseT {}

/// **Access function** of [`MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER`], bits 15 and 14: what
/// [`MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER`] stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum ManageableDeviceAccessFunction {
    /// **Address**: [`MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER`] holds the clause 45 register address (`MMDACR_FN_ADDRESS` in
    /// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
    Address,
    /// **Data with no post increment**: [`MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER`] holds the register's word
    /// (`MMDACR_FN_DATANPI` in `sys/dev/mii/mii.h` of OpenBSD and FreeBSD, `MMDACR_FN_DATA` in
    /// NetBSD's).
    DataNoPostIncrement,
    /// **Data with post increment on reads and writes**: [`MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER`] holds the word, and the
    /// address goes up by one after each access (`MMDACR_FN_DATAPIRW` in `sys/dev/mii/mii.h` of
    /// OpenBSD and FreeBSD, `MMDACR_FN_DATA_INC_RW` in NetBSD's).
    DataPostIncrementOnReadAndWrite,
    /// **Data with post increment on writes only**: [`MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER`] holds the word, and the address
    /// goes up by one after each write (`MMDACR_FN_DATAPIW` in `sys/dev/mii/mii.h` of OpenBSD and
    /// FreeBSD, `MMDACR_FN_DATA_INC_W` in NetBSD's).
    DataPostIncrementOnWriteOnly,
}

/// **Management data input/output (MDIO) manageable device access control register value**, the
/// standard's `MMD access control`, [`MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER`] (`MII_MMDACR` in
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
#[doc(alias = "MMD access control")]
#[doc(alias = "MII_MMDACR")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct ManageableDeviceAccessControl(u16);

impl ManageableDeviceAccessControl {
    /// **Value from bits**, the register's word as read. It keeps every bit, reserved bits
    /// included.
    #[must_use]
    pub const fn from_bits(bits: u16) -> Self {
        Self(bits)
    }

    /// **Bits of the value**, the word to write to the register.
    #[must_use]
    pub const fn to_bits(self) -> u16 {
        self.0
    }

    /// **Access function** (bits 15 and 14; `MMDACR_FUNCMASK` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the names appendix gives the accessor and only the tests read it"
        )
    )]
    #[must_use]
    pub const fn access_function(self) -> ManageableDeviceAccessFunction {
        match self.0 & 0xc000 {
            0x0000 => ManageableDeviceAccessFunction::Address,
            0x4000 => ManageableDeviceAccessFunction::DataNoPostIncrement,
            0x8000 => ManageableDeviceAccessFunction::DataPostIncrementOnReadAndWrite,
            _ => ManageableDeviceAccessFunction::DataPostIncrementOnWriteOnly,
        }
    }

    /// **Access function** (bits 15 and 14): this value with the function replaced and every other
    /// bit as found.
    #[must_use]
    pub const fn with_access_function(self, value: ManageableDeviceAccessFunction) -> Self {
        let bits = match value {
            ManageableDeviceAccessFunction::Address => 0x0000,
            ManageableDeviceAccessFunction::DataNoPostIncrement => 0x4000,
            ManageableDeviceAccessFunction::DataPostIncrementOnReadAndWrite => 0x8000,
            ManageableDeviceAccessFunction::DataPostIncrementOnWriteOnly => 0xc000,
        };
        Self(replace(self.0, 0xc000, bits))
    }

    /// **Device address** (bits 4 to 0; `MMDACR_DADDRMASK` in `sys/dev/mii/mii.h` of OpenBSD,
    /// FreeBSD and NetBSD).
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the names appendix gives the accessor and only the tests read it"
        )
    )]
    #[must_use]
    pub const fn device_address(self) -> ManageableDeviceAddress {
        // Five bits are at most 31, so the number is always an address.
        ManageableDeviceAddress::new((self.0 & 0x001f) as u8).unwrap()
    }

    /// **Device address** (bits 4 to 0): this value with the address replaced and every other bit
    /// as found.
    #[must_use]
    pub const fn with_device_address(self, value: ManageableDeviceAddress) -> Self {
        Self(replace(self.0, 0x001f, value.get() as u16))
    }
}

impl sealed::Sealed for ManageableDeviceAccessControl {}

impl RegisterValue for ManageableDeviceAccessControl {
    const LOCATION: RegisterLocation =
        RegisterLocation::ClauseTwentyTwo(MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER);

    fn from_bits(bits: u16) -> Self {
        Self::from_bits(bits)
    }

    fn to_bits(self) -> u16 {
        Self::to_bits(self)
    }
}

impl WritableRegisterValue for ManageableDeviceAccessControl {}

/// **Physical layer device identifier**: [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`] and
/// [`PHYSICAL_LAYER_DEVICE_ID_2_REGISTER`] as one 32-bit value,
/// [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`] in the high half (`MII_PHYIDR1` and `MII_PHYIDR2` in
/// `sys/dev/mii/mii.h` of OpenBSD, FreeBSD and NetBSD).
///
/// # Examples
///
/// ```
/// use ethernet_physical_layer_device::PhysicalLayerDeviceId;
///
/// let id = PhysicalLayerDeviceId::from_bits(0x4f51_e91b);
/// assert_eq!(id.organizationally_unique_id(), 0x00c8_2b5e);
/// assert_eq!(id.model_number(), 0x11);
/// assert_eq!(id.revision_number(), 0xb);
/// ```
#[doc(alias = "MII_PHYIDR1")]
#[doc(alias = "MII_PHYIDR2")]
#[doc(alias = "MII_OUI")]
#[doc(alias = "MII_MODEL")]
#[doc(alias = "MII_REV")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PhysicalLayerDeviceId(u32);

impl PhysicalLayerDeviceId {
    /// **Identifier from bits**, the standard's two identifier words,
    /// [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`] in the high half.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Self {
        Self(bits)
    }

    /// **Bits of the identifier**, [`PHYSICAL_LAYER_DEVICE_ID_1_REGISTER`] in the high half.
    #[must_use]
    pub const fn to_bits(self) -> u32 {
        self.0
    }

    /// **Organizationally unique identifier (OUI)** (`MII_OUI` in NetBSD's `sys/dev/mii/miivar.h`).
    ///
    /// These are the 22 bits the two registers carry, in the published form of the identifier: each
    /// byte is bit-reversed, as NetBSD's `mii_oui` does. OpenBSD's `MII_OUI` returns the raw order.
    #[doc(alias = "MII_OUI")]
    #[must_use]
    pub const fn organizationally_unique_id(self) -> u32 {
        let high = self.0 >> 16;
        let low = self.0 & 0xffff;
        let raw = (high << 6) + (low >> 10);
        raw.reverse_bits().swap_bytes()
    }

    /// **Model number**, bits 9 to 4 of [`PHYSICAL_LAYER_DEVICE_ID_2_REGISTER`] (`MII_MODEL` in
    /// NetBSD's
    /// `sys/dev/mii/miivar.h`).
    #[doc(alias = "MII_MODEL")]
    #[must_use]
    pub const fn model_number(self) -> u8 {
        ((self.0 & 0x03f0) >> 4) as u8
    }

    /// **Revision number**, bits 3 to 0 of [`PHYSICAL_LAYER_DEVICE_ID_2_REGISTER`] (`MII_REV` in
    /// NetBSD's
    /// `sys/dev/mii/miivar.h`).
    #[doc(alias = "MII_REV")]
    #[must_use]
    pub const fn revision_number(self) -> u8 {
        (self.0 & 0x000f) as u8
    }
}
