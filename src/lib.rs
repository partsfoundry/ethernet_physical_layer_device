//! The registers and the link decode of an Ethernet physical (PHY) layer device.
//!
//! The registers are the clause 22 registers of IEEE (Institute of Electrical and Electronics
//! Engineers) 802.3 and clause 45 register 7.32 (the MultiGBASE-T autonegotiation control 1
//! register), and the decode goes from the clause 22 registers to a link's speed and duplex. The
//! crate is `no_std` and contains no `unsafe` code. This version holds the bus and register
//! addresses and typed values for the registers it decodes, the trait a driver implements for its
//! management data input/output (MDIO) bus, typed reads and writes of those registers, the access
//! window that reaches clause 45 registers through clause 22, and the link decode with the
//! functions that read a device for it. A Kani proof harness checks the decode over every value
//! of the registers it takes.
//!
//! Name: ratified 2026-12-08 (UTC).
//!

//! # License
//!
//! The link decode comes from OpenBSD's `ukphy_status` (`sys/dev/mii/ukphy_subr.c`), which carries
//! this notice:
//!
//! ```text
//! SPDX-License-Identifier: BSD-2-Clause
//!
//! Copyright (c) 1998 The NetBSD Foundation, Inc.
//! All rights reserved.
//!
//! This code is derived from software contributed to The NetBSD Foundation
//! by Jason R. Thorpe of the Numerical Aerospace Simulation Facility,
//! NASA Ames Research Center, and by Frank van der Linden.
//!
//! Redistribution and use in source and binary forms, with or without
//! modification, are permitted provided that the following conditions
//! are met:
//! 1. Redistributions of source code must retain the above copyright
//!    notice, this list of conditions and the following disclaimer.
//! 2. Redistributions in binary form must reproduce the above copyright
//!    notice, this list of conditions and the following disclaimer in the
//!    documentation and/or other materials provided with the distribution.
//!
//! THIS SOFTWARE IS PROVIDED BY THE NETBSD FOUNDATION, INC. AND CONTRIBUTORS
//! ``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
//! TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
//! PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE FOUNDATION OR CONTRIBUTORS
//! BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
//! CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
//! SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
//! INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
//! CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
//! ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
//! POSSIBILITY OF SUCH DAMAGE.
//! ```

#![no_std]
#![deny(unsafe_code)]

mod address;
mod bus;
mod link;
mod physical_layer_device;
mod registers;

pub use address::{
    ClauseFortyFiveRegister, ClauseTwentyTwoRegister, ManageableDeviceAddress,
    PhysicalLayerDeviceBusAddress,
};
pub use bus::{
    ManagementDataIo, modify_register, read_register, read_through_access_window, write_register,
    write_through_access_window,
};
pub use physical_layer_device::{
    is_link_up, physical_layer_device_id, read_link, restart_autonegotiation,
};
pub use registers::{
    AUTONEGOTIATION_ADVERTISEMENT_REGISTER, AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER,
    AUTONEGOTIATION_EXPANSION_REGISTER, AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER,
    AUTONEGOTIATION_MANAGEABLE_DEVICE, AutonegotiationAdvertisement,
    AutonegotiationControl1MultiGBaseT, AutonegotiationExpansion,
    AutonegotiationLinkPartnerAbility, BASIC_MODE_CONTROL_REGISTER, BASIC_MODE_STATUS_REGISTER,
    BasicModeControl, BasicModeStatus, CONTROL_1000BASE_T_REGISTER, Control1000BaseT,
    EXTENDED_STATUS_REGISTER, ExtendedStatus, MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER,
    MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER, PHYSICAL_LAYER_DEVICE_ID_1_REGISTER,
    PHYSICAL_LAYER_DEVICE_ID_2_REGISTER, PhysicalLayerDeviceId, PortType, ProtocolSelector,
    RegisterLocation, RegisterValue, Role, STATUS_1000BASE_T_REGISTER, SpeedSelection,
    Status1000BaseT, TestMode, WritableRegisterValue,
};

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests;

#[cfg(kani)]
mod verification;

/// Runs the README's examples as doc tests, so the README cannot drift from the code.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
