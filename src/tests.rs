//! The tests, written against the literal bit positions of the standard's register tables.

use std::vec::Vec;

use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};

use crate::link::link_from_registers;
use crate::registers::{
    ManageableDeviceAccessControl, ManageableDeviceAccessFunction, PhysicalLayerDeviceIdRegister1,
    PhysicalLayerDeviceIdRegister2,
};
use crate::{
    AUTONEGOTIATION_ADVERTISEMENT_REGISTER, AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER,
    AUTONEGOTIATION_EXPANSION_REGISTER, AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER,
    AUTONEGOTIATION_MANAGEABLE_DEVICE, AutonegotiationAdvertisement,
    AutonegotiationControl1MultiGBaseT, AutonegotiationExpansion,
    AutonegotiationLinkPartnerAbility, BASIC_MODE_CONTROL_REGISTER, BASIC_MODE_STATUS_REGISTER,
    BasicModeControl, BasicModeStatus, CONTROL_1000BASE_T_REGISTER, ClauseFortyFiveRegister,
    ClauseTwentyTwoRegister, Control1000BaseT, EXTENDED_STATUS_REGISTER, ExtendedStatus,
    MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER, MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER,
    ManageableDeviceAddress, PHYSICAL_LAYER_DEVICE_ID_1_REGISTER,
    PHYSICAL_LAYER_DEVICE_ID_2_REGISTER, PhysicalLayerDeviceBusAddress, PhysicalLayerDeviceId,
    PortType, ProtocolSelector, RegisterLocation, RegisterValue, Role, STATUS_1000BASE_T_REGISTER,
    SpeedSelection, Status1000BaseT, TestMode, WritableRegisterValue,
};
use crate::{
    ManagementDataIo, modify_register, read_register, read_through_access_window, write_register,
    write_through_access_window,
};
use crate::{is_link_up, physical_layer_device_id, read_link, restart_autonegotiation};

/// The lines of the BSD-2-Clause notice in `source`, without the documentation comment prefix.
fn notice(source: &str) -> impl Iterator<Item = &str> {
    source
        .lines()
        .map(|line| {
            line.strip_prefix("//! ")
                .or_else(|| (line == "//!").then_some(""))
                .unwrap_or(line)
        })
        .skip_while(|line| *line != "SPDX-License-Identifier: BSD-2-Clause")
        .take_while(|line| *line != "```")
}

/// The BSD-2-Clause notice in the README and the one in the crate documentation are the same
/// text, line by line, and neither extraction comes back empty.
#[test]
fn readme_and_crate_documentation_carry_the_same_notice() {
    let readme = include_str!("../README.md");
    let crate_documentation = include_str!("lib.rs");
    assert!(notice(readme).count() > 20);
    assert!(notice(readme).eq(notice(crate_documentation)));
}

/// A getter of one bit, with the position of that bit.
type Getter<T> = (u32, fn(T) -> bool);

/// Each getter is true on the word with only its bit set, and false on the word with every bit
/// but its own.
fn check_getters<T: RegisterValue>(getters: &[Getter<T>]) {
    for &(bit, get) in getters {
        assert!(get(T::from_bits(1 << bit)), "bit {bit}");
        assert!(!get(T::from_bits(!(1 << bit))), "bit {bit}");
    }
}

/// A setter of one bit, with the position of that bit.
type Setter<T> = (u32, fn(T, bool) -> T);

/// Each setter changes its own bit and no other, from all zeros and from all ones.
fn check_setters<T: WritableRegisterValue>(setters: &[Setter<T>]) {
    for &(bit, set) in setters {
        let mask: u16 = 1 << bit;
        for start in [0x0000, 0xffff] {
            assert_eq!(
                set(T::from_bits(start), true).to_bits(),
                start | mask,
                "bit {bit}"
            );
            assert_eq!(
                set(T::from_bits(start), false).to_bits(),
                start & !mask,
                "bit {bit}"
            );
        }
    }
}

/// Every word comes back unchanged through the trait.
fn check_every_word_through_the_trait<T: RegisterValue>() {
    for raw in 0..=u16::MAX {
        assert_eq!(<T as RegisterValue>::from_bits(raw).to_bits(), raw);
        assert_eq!(RegisterValue::to_bits(T::from_bits(raw)), raw);
    }
}

macro_rules! check_every_word {
    ($($register:ty),+) => {$(
        for raw in 0..=u16::MAX {
            assert_eq!(<$register>::from_bits(raw).to_bits(), raw);
        }
        check_every_word_through_the_trait::<$register>();
    )+};
}

#[test]
fn every_register_keeps_every_word() {
    check_every_word!(
        BasicModeControl,
        BasicModeStatus,
        AutonegotiationAdvertisement,
        AutonegotiationLinkPartnerAbility,
        AutonegotiationExpansion,
        Control1000BaseT,
        Status1000BaseT,
        ExtendedStatus,
        AutonegotiationControl1MultiGBaseT,
        ManageableDeviceAccessControl
    );
    check_every_word_through_the_trait::<PhysicalLayerDeviceIdRegister1>();
    check_every_word_through_the_trait::<PhysicalLayerDeviceIdRegister2>();
}

#[test]
fn every_register_constant_has_its_number() {
    let constants: [(ClauseTwentyTwoRegister, u8); 12] = [
        (BASIC_MODE_CONTROL_REGISTER, 0),
        (BASIC_MODE_STATUS_REGISTER, 1),
        (PHYSICAL_LAYER_DEVICE_ID_1_REGISTER, 2),
        (PHYSICAL_LAYER_DEVICE_ID_2_REGISTER, 3),
        (AUTONEGOTIATION_ADVERTISEMENT_REGISTER, 4),
        (AUTONEGOTIATION_LINK_PARTNER_ABILITY_REGISTER, 5),
        (AUTONEGOTIATION_EXPANSION_REGISTER, 6),
        (CONTROL_1000BASE_T_REGISTER, 9),
        (STATUS_1000BASE_T_REGISTER, 10),
        (MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER, 13),
        (MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER, 14),
        (EXTENDED_STATUS_REGISTER, 15),
    ];
    for (constant, number) in constants {
        assert_eq!(constant.get(), number);
    }
    let device: ManageableDeviceAddress = AUTONEGOTIATION_MANAGEABLE_DEVICE;
    assert_eq!(device.get(), 7);
    let register: ClauseFortyFiveRegister = AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER;
    assert_eq!(register.get(), 32);
}

#[test]
fn every_register_type_has_its_location() {
    fn clause_twenty_two(number: u8) -> RegisterLocation {
        RegisterLocation::ClauseTwentyTwo(ClauseTwentyTwoRegister::new(number).unwrap())
    }
    assert_eq!(BasicModeControl::LOCATION, clause_twenty_two(0));
    assert_eq!(BasicModeStatus::LOCATION, clause_twenty_two(1));
    assert_eq!(AutonegotiationAdvertisement::LOCATION, clause_twenty_two(4));
    assert_eq!(
        AutonegotiationLinkPartnerAbility::LOCATION,
        clause_twenty_two(5)
    );
    assert_eq!(AutonegotiationExpansion::LOCATION, clause_twenty_two(6));
    assert_eq!(Control1000BaseT::LOCATION, clause_twenty_two(9));
    assert_eq!(Status1000BaseT::LOCATION, clause_twenty_two(10));
    assert_eq!(ExtendedStatus::LOCATION, clause_twenty_two(15));
    assert_eq!(
        ManageableDeviceAccessControl::LOCATION,
        clause_twenty_two(13)
    );
    assert_eq!(
        AutonegotiationControl1MultiGBaseT::LOCATION,
        RegisterLocation::ManageableDevice(
            ManageableDeviceAddress::new(7).unwrap(),
            ClauseFortyFiveRegister::new(32),
        )
    );
    assert_eq!(
        PhysicalLayerDeviceIdRegister1::LOCATION,
        clause_twenty_two(2)
    );
    assert_eq!(
        PhysicalLayerDeviceIdRegister2::LOCATION,
        clause_twenty_two(3)
    );
}

#[test]
fn basic_mode_control_bits() {
    check_getters::<BasicModeControl>(&[
        (15, BasicModeControl::is_reset_in_progress),
        (14, BasicModeControl::is_loopback_enabled),
        (12, BasicModeControl::is_autonegotiation_enabled),
        (11, BasicModeControl::is_powered_down),
        (10, BasicModeControl::is_isolated),
        (9, BasicModeControl::is_autonegotiation_restart_in_progress),
        (8, BasicModeControl::is_full_duplex),
        (7, BasicModeControl::is_collision_test_enabled),
        (5, BasicModeControl::is_unidirectional_enabled),
    ]);
    check_setters::<BasicModeControl>(&[
        (15, BasicModeControl::with_reset),
        (14, BasicModeControl::with_loopback),
        (12, BasicModeControl::with_autonegotiation),
        (11, BasicModeControl::with_power_down),
        (10, BasicModeControl::with_isolation),
        (9, BasicModeControl::with_autonegotiation_restart),
        (8, BasicModeControl::with_full_duplex),
        (7, BasicModeControl::with_collision_test),
        (5, BasicModeControl::with_unidirectional),
    ]);
}

#[test]
fn speed_selection_values() {
    let values = [
        (0x0000, SpeedSelection::TenMegabitsPerSecond),
        (0x2000, SpeedSelection::HundredMegabitsPerSecond),
        (0x0040, SpeedSelection::ThousandMegabitsPerSecond),
    ];
    for (bits, value) in values {
        for rest in [0x0000, !0x2040] {
            let word = BasicModeControl::from_bits(rest | bits);
            assert_eq!(word.speed_selection(), Some(value));
        }
        for start in [0x0000, 0xffff] {
            let word = BasicModeControl::from_bits(start).with_speed_selection(value);
            assert_eq!(word.to_bits(), (start & !0x2040) | bits);
        }
    }
    assert_eq!(BasicModeControl::from_bits(0x2040).speed_selection(), None);
    assert_eq!(BasicModeControl::from_bits(0xffff).speed_selection(), None);
}

#[test]
fn speed_selection_rates() {
    let rates = [
        (SpeedSelection::TenMegabitsPerSecond, 10),
        (SpeedSelection::HundredMegabitsPerSecond, 100),
        (SpeedSelection::ThousandMegabitsPerSecond, 1000),
    ];
    for (speed, rate) in rates {
        assert_eq!(speed.megabits_per_second(), MegabitsPerSecond::new(rate));
    }
}

#[test]
fn basic_mode_status_bits() {
    check_getters::<BasicModeStatus>(&[
        (15, BasicModeStatus::supports_100base_t4),
        (14, BasicModeStatus::supports_100base_x_full_duplex),
        (13, BasicModeStatus::supports_100base_x_half_duplex),
        (
            12,
            BasicModeStatus::supports_10_megabits_per_second_full_duplex,
        ),
        (
            11,
            BasicModeStatus::supports_10_megabits_per_second_half_duplex,
        ),
        (10, BasicModeStatus::supports_100base_t2_full_duplex),
        (9, BasicModeStatus::supports_100base_t2_half_duplex),
        (8, BasicModeStatus::supports_extended_status),
        (7, BasicModeStatus::supports_unidirectional),
        (
            6,
            BasicModeStatus::supports_management_frame_preamble_suppression,
        ),
        (5, BasicModeStatus::is_autonegotiation_complete),
        (4, BasicModeStatus::has_remote_fault),
        (3, BasicModeStatus::supports_autonegotiation),
        (2, BasicModeStatus::has_link_stayed_up_since_last_read),
        (1, BasicModeStatus::has_jabber_detected),
        (0, BasicModeStatus::supports_extended_capabilities),
    ]);
}

#[test]
fn autonegotiation_advertisement_bits() {
    check_getters::<AutonegotiationAdvertisement>(&[
        (15, AutonegotiationAdvertisement::advertises_next_page),
        (13, AutonegotiationAdvertisement::advertises_remote_fault),
        (
            12,
            AutonegotiationAdvertisement::advertises_extended_next_page,
        ),
        (
            11,
            AutonegotiationAdvertisement::advertises_asymmetric_pause,
        ),
        (10, AutonegotiationAdvertisement::advertises_pause),
        (9, AutonegotiationAdvertisement::advertises_100base_t4),
        (
            8,
            AutonegotiationAdvertisement::advertises_100base_tx_full_duplex,
        ),
        (
            7,
            AutonegotiationAdvertisement::advertises_100base_tx_half_duplex,
        ),
        (
            6,
            AutonegotiationAdvertisement::advertises_10base_t_full_duplex,
        ),
        (
            5,
            AutonegotiationAdvertisement::advertises_10base_t_half_duplex,
        ),
    ]);
    check_setters::<AutonegotiationAdvertisement>(&[
        (15, AutonegotiationAdvertisement::with_next_page),
        (13, AutonegotiationAdvertisement::with_remote_fault),
        (12, AutonegotiationAdvertisement::with_extended_next_page),
        (11, AutonegotiationAdvertisement::with_asymmetric_pause),
        (10, AutonegotiationAdvertisement::with_pause),
        (9, AutonegotiationAdvertisement::with_100base_t4),
        (8, AutonegotiationAdvertisement::with_100base_tx_full_duplex),
        (7, AutonegotiationAdvertisement::with_100base_tx_half_duplex),
        (6, AutonegotiationAdvertisement::with_10base_t_full_duplex),
        (5, AutonegotiationAdvertisement::with_10base_t_half_duplex),
    ]);
}

#[test]
fn protocol_selector_values() {
    let value = Some(ProtocolSelector::Ieee802_3);
    for field in 0x0000..=0x001f {
        for rest in [0x0000, !0x001f] {
            let expected = if field == 1 { value } else { None };
            let advertisement = AutonegotiationAdvertisement::from_bits(rest | field);
            let partner = AutonegotiationLinkPartnerAbility::from_bits(rest | field);
            assert_eq!(advertisement.protocol_selector(), expected);
            assert_eq!(partner.protocol_selector(), expected);
        }
    }
    for start in [0x0000, 0xffff] {
        let word = AutonegotiationAdvertisement::from_bits(start)
            .with_protocol_selector(ProtocolSelector::Ieee802_3);
        assert_eq!(word.to_bits(), (start & !0x001f) | 0x0001);
    }
}

#[test]
fn autonegotiation_link_partner_ability_bits() {
    type Ability = AutonegotiationLinkPartnerAbility;
    check_getters::<Ability>(&[
        (15, Ability::link_partner_supports_next_page),
        (14, Ability::link_partner_acknowledges_page),
        (13, Ability::link_partner_reports_remote_fault),
        (12, Ability::link_partner_supports_extended_next_page),
        (11, Ability::link_partner_supports_asymmetric_pause),
        (10, Ability::link_partner_supports_pause),
        (9, Ability::link_partner_supports_100base_t4),
        (8, Ability::link_partner_supports_100base_tx_full_duplex),
        (7, Ability::link_partner_supports_100base_tx_half_duplex),
        (6, Ability::link_partner_supports_10base_t_full_duplex),
        (5, Ability::link_partner_supports_10base_t_half_duplex),
    ]);
}

#[test]
fn autonegotiation_expansion_bits() {
    check_getters::<AutonegotiationExpansion>(&[
        (
            6,
            AutonegotiationExpansion::supports_next_page_storage_location,
        ),
        (
            5,
            AutonegotiationExpansion::is_received_next_page_in_register_8,
        ),
        (4, AutonegotiationExpansion::has_parallel_detection_fault),
        (3, AutonegotiationExpansion::link_partner_supports_next_page),
        (2, AutonegotiationExpansion::supports_next_page),
        (1, AutonegotiationExpansion::has_page_received),
        (
            0,
            AutonegotiationExpansion::link_partner_supports_autonegotiation,
        ),
    ]);
}

#[test]
fn control_1000base_t_bits() {
    check_getters::<Control1000BaseT>(&[
        (12, Control1000BaseT::is_manual_leader_follower_enabled),
        (9, Control1000BaseT::advertises_1000base_t_full_duplex),
        (8, Control1000BaseT::advertises_1000base_t_half_duplex),
    ]);
    check_setters::<Control1000BaseT>(&[
        (12, Control1000BaseT::with_manual_leader_follower),
        (9, Control1000BaseT::with_1000base_t_full_duplex),
        (8, Control1000BaseT::with_1000base_t_half_duplex),
    ]);
}

#[test]
fn test_mode_values() {
    let values = [
        (0x0000, TestMode::Normal),
        (0x2000, TestMode::TransmitWaveform),
        (0x4000, TestMode::TransmitJitterAsLeader),
        (0x6000, TestMode::TransmitJitterAsFollower),
        (0x8000, TestMode::TransmitterDistortion),
    ];
    for (bits, value) in values {
        for rest in [0x0000, 0x1fff] {
            let word = Control1000BaseT::from_bits(rest | bits);
            assert_eq!(word.test_mode(), Some(value));
        }
        for start in [0x0000, 0xffff] {
            let word = Control1000BaseT::from_bits(start).with_test_mode(value);
            assert_eq!(word.to_bits(), (start & 0x1fff) | bits);
        }
    }
    for reserved in [0xa000, 0xc000, 0xe000] {
        assert_eq!(Control1000BaseT::from_bits(reserved).test_mode(), None);
        assert_eq!(
            Control1000BaseT::from_bits(reserved | 0x1fff).test_mode(),
            None
        );
    }
}

#[test]
fn manual_leader_follower_role_values() {
    for (word, role) in [(0x0800, Role::Leader), (!0x0800, Role::Follower)] {
        let value = Control1000BaseT::from_bits(word);
        assert_eq!(value.manual_leader_follower_role(), role);
    }
    for start in [0x0000, 0xffff] {
        let word = Control1000BaseT::from_bits(start);
        let leader = word.with_manual_leader_follower_role(Role::Leader);
        let follower = word.with_manual_leader_follower_role(Role::Follower);
        assert_eq!(leader.to_bits(), start | 0x0800);
        assert_eq!(follower.to_bits(), start & !0x0800);
    }
}

#[test]
fn port_type_values() {
    for (word, port) in [
        (0x0400, PortType::Multiport),
        (!0x0400, PortType::SinglePort),
    ] {
        assert_eq!(Control1000BaseT::from_bits(word).port_type(), port);
    }
    for start in [0x0000, 0xffff] {
        let word = Control1000BaseT::from_bits(start);
        let multiport = word.with_port_type(PortType::Multiport);
        let single = word.with_port_type(PortType::SinglePort);
        assert_eq!(multiport.to_bits(), start | 0x0400);
        assert_eq!(single.to_bits(), start & !0x0400);
    }
}

#[test]
fn status_1000base_t_bits() {
    check_getters::<Status1000BaseT>(&[
        (15, Status1000BaseT::has_leader_follower_configuration_fault),
        (13, Status1000BaseT::is_local_receiver_ok),
        (12, Status1000BaseT::is_remote_receiver_ok),
        (
            11,
            Status1000BaseT::link_partner_supports_1000base_t_full_duplex,
        ),
        (
            10,
            Status1000BaseT::link_partner_supports_1000base_t_half_duplex,
        ),
    ]);
    for (word, role) in [(0x4000, Role::Leader), (!0x4000, Role::Follower)] {
        let value = Status1000BaseT::from_bits(word);
        assert_eq!(value.leader_follower_resolution(), role);
    }
    for count in 0..=u8::MAX {
        for rest in [0x0000, 0xff00] {
            let value = Status1000BaseT::from_bits(rest | u16::from(count));
            assert_eq!(value.idle_error_count(), count);
        }
    }
}

#[test]
fn extended_status_bits() {
    check_getters::<ExtendedStatus>(&[
        (15, ExtendedStatus::supports_1000base_x_full_duplex),
        (14, ExtendedStatus::supports_1000base_x_half_duplex),
        (13, ExtendedStatus::supports_1000base_t_full_duplex),
        (12, ExtendedStatus::supports_1000base_t_half_duplex),
    ]);
}

#[test]
fn autonegotiation_control_1_multigbase_t_bits() {
    type Control = AutonegotiationControl1MultiGBaseT;
    check_getters::<Control>(&[
        (12, Control::advertises_10gbase_t),
        (8, Control::advertises_5gbase_t),
        (7, Control::advertises_2_5gbase_t),
    ]);
    check_setters::<Control>(&[
        (12, Control::with_10gbase_t),
        (8, Control::with_5gbase_t),
        (7, Control::with_2_5gbase_t),
    ]);
}

#[test]
fn five_bit_numbers_stop_at_31() {
    macro_rules! check {
        ($($checked:ident),+) => {$(
            assert_eq!($checked::new(0).map($checked::get), Some(0));
            assert_eq!($checked::new(31).map($checked::get), Some(31));
            assert_eq!($checked::new(32), None);
            assert_eq!($checked::new(255), None);
        )+};
    }
    check!(
        PhysicalLayerDeviceBusAddress,
        ClauseTwentyTwoRegister,
        ManageableDeviceAddress
    );
}

#[test]
fn clause_forty_five_registers_take_every_number() {
    assert_eq!(ClauseFortyFiveRegister::new(0).get(), 0);
    assert_eq!(ClauseFortyFiveRegister::new(u16::MAX).get(), u16::MAX);
}

#[test]
fn physical_layer_device_id_fields() {
    let id = PhysicalLayerDeviceId::from_bits(0x4f51_e91b);
    assert_eq!(id.to_bits(), 0x4f51_e91b);
    assert_eq!(id.organizationally_unique_id(), 0x00c8_2b5e);
    assert_eq!(id.model_number(), 0x11);
    assert_eq!(id.revision_number(), 0xb);
    let ones = PhysicalLayerDeviceId::from_bits(u32::MAX);
    assert_eq!(ones.organizationally_unique_id(), 0x00fc_ffff);
    assert_eq!(ones.model_number(), 0x3f);
    assert_eq!(ones.revision_number(), 0xf);
}

#[test]
fn manageable_device_access_function_values() {
    let values = [
        (0x0000, ManageableDeviceAccessFunction::Address),
        (0x4000, ManageableDeviceAccessFunction::DataNoPostIncrement),
        (
            0x8000,
            ManageableDeviceAccessFunction::DataPostIncrementOnReadAndWrite,
        ),
        (
            0xc000,
            ManageableDeviceAccessFunction::DataPostIncrementOnWriteOnly,
        ),
    ];
    for (bits, value) in values {
        for rest in [0x0000, 0x3fff] {
            let word = ManageableDeviceAccessControl::from_bits(rest | bits);
            assert_eq!(word.access_function(), value);
        }
        for start in [0x0000, 0xffff] {
            let word = ManageableDeviceAccessControl::from_bits(start).with_access_function(value);
            assert_eq!(word.to_bits(), (start & 0x3fff) | bits);
        }
    }
}

#[test]
fn manageable_device_access_device_numbers() {
    for number in [0_u8, 31] {
        let device = ManageableDeviceAddress::new(number).unwrap();
        for rest in [0x0000, 0xffe0] {
            let word = ManageableDeviceAccessControl::from_bits(rest | u16::from(number));
            assert_eq!(word.device_address(), device);
        }
        for start in [0x0000, 0xffff] {
            let word = ManageableDeviceAccessControl::from_bits(start).with_device_address(device);
            assert_eq!(word.to_bits(), (start & 0xffe0) | u16::from(number));
        }
    }
}

/// One call of a bus, with its arguments as numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Call {
    /// A clause 22 read: bus address and register.
    Read(u8, u8),
    /// A clause 22 write: bus address, register and word.
    Write(u8, u8, u16),
}

/// The error of a fake bus: the number of the call that failed, counted from 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Failure(usize);

/// A bus that records every call and can fail at one call. A read of a register in `words`
/// answers its word and any other read answers `answer`. The first read of register 1 answers
/// `latched_status` when it is set, as a bit that latches low does.
#[derive(Default)]
struct FakeBus {
    calls: Vec<Call>,
    answer: u16,
    words: Vec<(u8, u16)>,
    latched_status: Option<u16>,
    failing_call: Option<usize>,
}

impl FakeBus {
    fn answering(answer: u16) -> Self {
        Self {
            answer,
            ..Self::default()
        }
    }

    fn failing_at(call: usize) -> Self {
        Self {
            failing_call: Some(call),
            ..Self::default()
        }
    }

    fn record(&mut self, call: Call) -> Result<(), Failure> {
        self.calls.push(call);
        if self.failing_call == Some(self.calls.len()) {
            Err(Failure(self.calls.len()))
        } else {
            Ok(())
        }
    }
}

impl ManagementDataIo for FakeBus {
    type Error = Failure;

    fn read(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Failure> {
        let number = register.get();
        self.record(Call::Read(bus_address.get(), number))?;
        if number == 1
            && let Some(word) = self.latched_status.take()
        {
            return Ok(word);
        }
        let word = self.words.iter().find(|(register, _)| *register == number);
        Ok(word.map_or(self.answer, |&(_, word)| word))
    }

    fn write(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Failure> {
        self.record(Call::Write(bus_address.get(), register.get(), value))
    }
}

fn bus_address(number: u8) -> PhysicalLayerDeviceBusAddress {
    PhysicalLayerDeviceBusAddress::new(number).unwrap()
}

fn manageable_device(number: u8) -> ManageableDeviceAddress {
    ManageableDeviceAddress::new(number).unwrap()
}

/// The five calls of a window read on the physical layer device at `bus`.
fn window_read(bus: u8, selecting_word: u16, register: u16, data_word: u16) -> [Call; 5] {
    [
        Call::Write(bus, 13, selecting_word),
        Call::Write(bus, 14, register),
        Call::Write(bus, 13, data_word),
        Call::Read(bus, 14),
        Call::Write(bus, 13, 0),
    ]
}

/// The five calls of a window write on the physical layer device at `bus`.
fn window_write(
    bus: u8,
    selecting_word: u16,
    register: u16,
    data_word: u16,
    value: u16,
) -> [Call; 5] {
    [
        Call::Write(bus, 13, selecting_word),
        Call::Write(bus, 14, register),
        Call::Write(bus, 13, data_word),
        Call::Write(bus, 14, value),
        Call::Write(bus, 13, 0),
    ]
}

/// Bus address, device, register, and the register 13 words that select the register number and the data.
const WINDOWS: [(u8, u8, u16, u16, u16); 3] = [
    (3, 7, 32, 0x0007, 0x4007),
    (0, 1, 0x0000, 0x0001, 0x4001),
    (31, 31, 0xffff, 0x001f, 0x401f),
];

#[test]
fn window_read_makes_five_calls() {
    for (bus, device, register, selecting_word, data_word) in WINDOWS {
        let mut fake = FakeBus::answering(0xbeef);
        let value = read_through_access_window(
            &mut fake,
            bus_address(bus),
            manageable_device(device),
            ClauseFortyFiveRegister::new(register),
        );
        assert_eq!(value, Ok(0xbeef));
        assert_eq!(
            fake.calls,
            window_read(bus, selecting_word, register, data_word)
        );
    }
}

#[test]
fn window_write_makes_five_calls() {
    for (bus, device, register, selecting_word, data_word) in WINDOWS {
        let mut fake = FakeBus::default();
        let result = write_through_access_window(
            &mut fake,
            bus_address(bus),
            manageable_device(device),
            ClauseFortyFiveRegister::new(register),
            0x1234,
        );
        assert_eq!(result, Ok(()));
        assert_eq!(
            fake.calls,
            window_write(bus, selecting_word, register, data_word, 0x1234)
        );
    }
}

#[test]
fn window_read_stops_at_the_first_failed_call() {
    for call in 1..=5 {
        let mut fake = FakeBus::failing_at(call);
        let value = read_through_access_window(
            &mut fake,
            bus_address(3),
            manageable_device(7),
            ClauseFortyFiveRegister::new(32),
        );
        assert_eq!(value, Err(Failure(call)));
        assert_eq!(fake.calls, window_read(3, 0x0007, 32, 0x4007)[..call]);
    }
}

#[test]
fn window_write_stops_at_the_first_failed_call() {
    for call in 1..=5 {
        let mut fake = FakeBus::failing_at(call);
        let result = write_through_access_window(
            &mut fake,
            bus_address(3),
            manageable_device(7),
            ClauseFortyFiveRegister::new(32),
            0x1234,
        );
        assert_eq!(result, Err(Failure(call)));
        assert_eq!(
            fake.calls,
            window_write(3, 0x0007, 32, 0x4007, 0x1234)[..call]
        );
    }
}

#[test]
fn provided_methods_run_the_window() {
    let device = manageable_device(7);
    let register = ClauseFortyFiveRegister::new(32);
    let mut fake = FakeBus::answering(0xbeef);
    let value = fake.read_manageable_device_register(bus_address(3), device, register);
    assert_eq!(value, Ok(0xbeef));
    assert_eq!(fake.calls, window_read(3, 0x0007, 32, 0x4007));
    let mut fake = FakeBus::default();
    let result = fake.write_manageable_device_register(bus_address(3), device, register, 0x1234);
    assert_eq!(result, Ok(()));
    assert_eq!(fake.calls, window_write(3, 0x0007, 32, 0x4007, 0x1234));
}

/// One call of a bus that overrides the clause 45 methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OverridingCall {
    Plain(Call),
    /// A clause 45 read: bus address, device and register.
    ManageableDeviceRead(u8, u8, u16),
    /// A clause 45 write: bus address, device, register and word.
    ManageableDeviceWrite(u8, u8, u16, u16),
}

/// A bus that overrides both provided methods.
#[derive(Default)]
struct OverridingBus {
    calls: Vec<OverridingCall>,
}

impl ManagementDataIo for OverridingBus {
    type Error = Failure;

    fn read(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Failure> {
        let call = Call::Read(bus_address.get(), register.get());
        self.calls.push(OverridingCall::Plain(call));
        Ok(0x1111)
    }

    fn write(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Failure> {
        let call = Call::Write(bus_address.get(), register.get(), value);
        self.calls.push(OverridingCall::Plain(call));
        Ok(())
    }

    fn read_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
    ) -> Result<u16, Failure> {
        self.calls.push(OverridingCall::ManageableDeviceRead(
            bus_address.get(),
            device.get(),
            register.get(),
        ));
        Ok(0x2222)
    }

    fn write_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
        value: u16,
    ) -> Result<(), Failure> {
        self.calls.push(OverridingCall::ManageableDeviceWrite(
            bus_address.get(),
            device.get(),
            register.get(),
            value,
        ));
        Ok(())
    }
}

/// Calls all four methods of a bus taken by value, so that a borrowed bus goes through the
/// implementation for `&mut T`.
fn call_every_method<B: ManagementDataIo<Error = Failure>>(mut bus: B) {
    let register = ClauseTwentyTwoRegister::new(4).unwrap();
    let device = manageable_device(7);
    let extended = ClauseFortyFiveRegister::new(32);
    assert_eq!(bus.read(bus_address(3), register), Ok(0x1111));
    assert_eq!(bus.write(bus_address(3), register, 0x1234), Ok(()));
    let value = bus.read_manageable_device_register(bus_address(3), device, extended);
    assert_eq!(value, Ok(0x2222));
    let result = bus.write_manageable_device_register(bus_address(3), device, extended, 0x5678);
    assert_eq!(result, Ok(()));
}

#[test]
fn borrowed_buses_forward_every_method() {
    let expected = [
        OverridingCall::Plain(Call::Read(3, 4)),
        OverridingCall::Plain(Call::Write(3, 4, 0x1234)),
        OverridingCall::ManageableDeviceRead(3, 7, 32),
        OverridingCall::ManageableDeviceWrite(3, 7, 32, 0x5678),
    ];

    let mut bus = OverridingBus::default();
    call_every_method(&mut bus);
    assert_eq!(bus.calls, expected);

    let mut bus = OverridingBus::default();
    call_every_method(&mut &mut bus);
    assert_eq!(bus.calls, expected);

    let mut bus = OverridingBus::default();
    let dynamic: &mut dyn ManagementDataIo<Error = Failure> = &mut bus;
    call_every_method(dynamic);
    assert_eq!(bus.calls, expected);
}

#[test]
fn typed_helpers_call_the_overridden_methods() {
    let mut bus = OverridingBus::default();
    let value = modify_register(
        &mut bus,
        bus_address(3),
        |value: AutonegotiationControl1MultiGBaseT| value.with_10gbase_t(true),
    );
    assert_eq!(value.map(|value| value.to_bits()), Ok(0x3222));
    assert_eq!(
        bus.calls,
        [
            OverridingCall::ManageableDeviceRead(3, 7, 32),
            OverridingCall::ManageableDeviceWrite(3, 7, 32, 0x3222),
        ]
    );
}

#[test]
fn typed_access_to_a_clause_22_register() {
    let mut fake = FakeBus::answering(0x0100);
    let value: Result<BasicModeControl, _> = read_register(&mut fake, bus_address(3));
    assert_eq!(value, Ok(BasicModeControl::from_bits(0x0100)));
    assert_eq!(fake.calls, [Call::Read(3, 0)]);

    let mut fake = FakeBus::default();
    let result = write_register(
        &mut fake,
        bus_address(3),
        BasicModeControl::from_bits(0x8001),
    );
    assert_eq!(result, Ok(()));
    assert_eq!(fake.calls, [Call::Write(3, 0, 0x8001)]);

    let mut fake = FakeBus::answering(0x0100);
    let value = modify_register(&mut fake, bus_address(3), |value: BasicModeControl| {
        value.with_reset(true)
    });
    assert_eq!(value, Ok(BasicModeControl::from_bits(0x8100)));
    assert_eq!(fake.calls, [Call::Read(3, 0), Call::Write(3, 0, 0x8100)]);
}

#[test]
fn typed_access_to_a_clause_45_register() {
    type Control = AutonegotiationControl1MultiGBaseT;

    let mut fake = FakeBus::answering(0x0001);
    let value: Result<Control, _> = read_register(&mut fake, bus_address(3));
    assert_eq!(value, Ok(Control::from_bits(0x0001)));
    assert_eq!(fake.calls, window_read(3, 0x0007, 32, 0x4007));

    let mut fake = FakeBus::default();
    let result = write_register(&mut fake, bus_address(3), Control::from_bits(0x8001));
    assert_eq!(result, Ok(()));
    assert_eq!(fake.calls, window_write(3, 0x0007, 32, 0x4007, 0x8001));

    let mut fake = FakeBus::answering(0x0001);
    let value = modify_register(&mut fake, bus_address(3), |value: Control| {
        value.with_10gbase_t(true)
    });
    assert_eq!(value, Ok(Control::from_bits(0x1001)));
    let mut expected = Vec::from(window_read(3, 0x0007, 32, 0x4007));
    expected.extend(window_write(3, 0x0007, 32, 0x4007, 0x1001));
    assert_eq!(fake.calls, expected);
}

/// Every failed call of typed access to `T`, whose read and write each take `calls` calls of the
/// bus: the error is returned, and after a failed read nothing is written.
fn check_failures_of_typed_access<T>(calls: usize)
where
    T: WritableRegisterValue + core::fmt::Debug + PartialEq,
{
    for call in 1..=calls {
        let mut fake = FakeBus::failing_at(call);
        let value: Result<T, _> = read_register(&mut fake, bus_address(3));
        assert_eq!(value, Err(Failure(call)));

        let mut fake = FakeBus::failing_at(call);
        let value = modify_register(&mut fake, bus_address(3), |value: T| value);
        assert_eq!(value, Err(Failure(call)));
        assert_eq!(fake.calls.len(), call);

        let mut fake = FakeBus::failing_at(call);
        let result = write_register(&mut fake, bus_address(3), T::from_bits(0));
        assert_eq!(result, Err(Failure(call)));

        let mut fake = FakeBus::failing_at(calls + call);
        let value = modify_register(&mut fake, bus_address(3), |value: T| value);
        assert_eq!(value, Err(Failure(calls + call)));
        assert_eq!(fake.calls.len(), calls + call);
    }
}

#[test]
fn typed_access_returns_a_failed_call() {
    check_failures_of_typed_access::<BasicModeControl>(1);
    check_failures_of_typed_access::<AutonegotiationControl1MultiGBaseT>(5);
}

#[test]
fn physical_layer_device_id_reads_registers_2_and_3() {
    let mut fake = FakeBus {
        words: Vec::from([(2, 0x4f51), (3, 0xe91b)]),
        ..FakeBus::default()
    };
    let id = physical_layer_device_id(&mut fake, bus_address(3)).unwrap();
    assert_eq!(fake.calls, [Call::Read(3, 2), Call::Read(3, 3)]);
    assert_eq!(id.to_bits(), 0x4f51_e91b);
    assert_eq!(id.organizationally_unique_id(), 0x00c8_2b5e);
    assert_eq!(id.model_number(), 0x11);
    assert_eq!(id.revision_number(), 0xb);

    for call in 1..=2 {
        let mut fake = FakeBus::failing_at(call);
        let id = physical_layer_device_id(&mut fake, bus_address(3));
        assert_eq!(id, Err(Failure(call)));
        assert_eq!(fake.calls.len(), call);
    }
}

#[test]
fn is_link_up_drops_the_first_read() {
    for (latched, current, expected) in [(0x0000, 0x0004, true), (0x0004, 0x0000, false)] {
        let mut fake = FakeBus {
            latched_status: Some(latched),
            ..FakeBus::answering(current)
        };
        assert_eq!(is_link_up(&mut fake, bus_address(3)), Ok(expected));
        assert_eq!(fake.calls, [Call::Read(3, 1), Call::Read(3, 1)]);
    }

    for call in 1..=2 {
        let mut fake = FakeBus::failing_at(call);
        assert_eq!(is_link_up(&mut fake, bus_address(3)), Err(Failure(call)));
        assert_eq!(fake.calls.len(), call);
    }
}

#[test]
fn restart_autonegotiation_keeps_every_other_bit() {
    for (before, after) in [(0x0000, 0x1200), (0xffff, 0xf3ff)] {
        let mut fake = FakeBus::answering(before);
        assert_eq!(restart_autonegotiation(&mut fake, bus_address(3)), Ok(()));
        assert_eq!(fake.calls, [Call::Read(3, 0), Call::Write(3, 0, after)]);
    }

    for call in 1..=2 {
        let mut fake = FakeBus::failing_at(call);
        let result = restart_autonegotiation(&mut fake, bus_address(3));
        assert_eq!(result, Err(Failure(call)));
        assert_eq!(fake.calls.len(), call);
    }
}

/// The words of the seven registers that the link decode takes.
#[derive(Debug, Clone, Copy)]
struct LinkWords {
    status: u16,
    control: u16,
    advertisement: u16,
    partner: u16,
    extended: u16,
    control_1000base_t: u16,
    status_1000base_t: u16,
}

/// A device whose two ends offer every speed, with autonegotiation on and complete.
const GIGABIT: LinkWords = LinkWords {
    // 100BASE-X and 10, extended status, autonegotiation complete and link.
    status: 0x7924,
    control: 0x1000,
    advertisement: 0x01e1,
    partner: 0x01e1,
    extended: 0x3000,
    control_1000base_t: 0x0300,
    status_1000base_t: 0x0c00,
};

/// Extended status, autonegotiation complete and link, with no other ability.
const BARE_STATUS: u16 = 0x0124;

impl LinkWords {
    fn bus(self) -> FakeBus {
        FakeBus {
            words: Vec::from([
                (1, self.status),
                (0, self.control),
                (4, self.advertisement),
                (5, self.partner),
                (15, self.extended),
                (9, self.control_1000base_t),
                (10, self.status_1000base_t),
            ]),
            ..FakeBus::default()
        }
    }

    fn link(self) -> Link {
        read_link(&mut self.bus(), bus_address(3)).unwrap()
    }

    /// The decode of these words, every one of them given, whatever `read_link` would read.
    fn decoded(self) -> Link {
        link_from_registers(
            BasicModeStatus::from_bits(self.status),
            BasicModeControl::from_bits(self.control),
            AutonegotiationAdvertisement::from_bits(self.advertisement),
            AutonegotiationLinkPartnerAbility::from_bits(self.partner),
            ExtendedStatus::from_bits(self.extended),
            Control1000BaseT::from_bits(self.control_1000base_t),
            Status1000BaseT::from_bits(self.status_1000base_t),
        )
    }

    /// The registers `read_link` reads from a device with these words.
    fn registers_read(self) -> Vec<u8> {
        let mut fake = self.bus();
        read_link(&mut fake, bus_address(3)).unwrap();
        fake.calls
            .iter()
            .map(|call| match *call {
                Call::Read(3, register) => register,
                other => panic!("{other:?}"),
            })
            .collect()
    }
}

fn up(speed: u32, duplex: Duplex) -> Link {
    Link::Up(Up::new(Some(MegabitsPerSecond::new(speed)), Some(duplex)))
}

#[test]
fn read_link_takes_the_highest_common_ability() {
    assert_eq!(GIGABIT.link(), up(1000, Duplex::Full));
    let half = LinkWords {
        control_1000base_t: 0x0100,
        ..GIGABIT
    };
    assert_eq!(half.link(), up(1000, Duplex::Half));

    for (common, expected) in [
        (0x03e0, up(100, Duplex::Full)),
        (0x02e0, up(100, Duplex::Half)),
        (0x0260, up(100, Duplex::Half)),
        (0x00e0, up(100, Duplex::Half)),
        (0x0060, up(10, Duplex::Full)),
        (0x0020, up(10, Duplex::Half)),
        (0x0000, Link::Down),
    ] {
        // Each end offers only `common` while the other offers everything.
        for words in [
            LinkWords {
                advertisement: common,
                partner: 0x03e1,
                control_1000base_t: 0,
                ..GIGABIT
            },
            LinkWords {
                advertisement: 0x03e1,
                partner: common,
                status_1000base_t: 0,
                ..GIGABIT
            },
        ] {
            assert_eq!(words.link(), expected, "{common:#06x}");
        }
    }
}

#[test]
fn read_link_needs_both_ends_and_the_gate_for_a_gigabit() {
    let hundred = up(100, Duplex::Full);
    // Each duplex on one end only.
    for (control_1000base_t, status_1000base_t) in
        [(0x0200, 0x0400), (0x0100, 0x0800), (0x0300, 0), (0, 0x0c00)]
    {
        let words = LinkWords {
            control_1000base_t,
            status_1000base_t,
            ..GIGABIT
        };
        assert_eq!(words.link(), hundred);
    }
    // No extended status bit, and extended status without 1000BASE-T. The decode gives no gigabit
    // even from words that `read_link` does not read.
    for words in [
        LinkWords {
            status: 0x7824,
            ..GIGABIT
        },
        LinkWords {
            extended: 0,
            ..GIGABIT
        },
    ] {
        assert_eq!(words.link(), hundred);
        assert_eq!(words.decoded(), hundred);
        let half = LinkWords {
            control_1000base_t: 0x0100,
            ..words
        };
        assert_eq!(half.decoded(), hundred);
    }
    // Either 1000BASE-T ability of register 15 opens the gate.
    for extended in [0x2000, 0x1000] {
        let words = LinkWords {
            extended,
            ..GIGABIT
        };
        assert_eq!(words.link(), up(1000, Duplex::Full));
    }
}

#[test]
fn read_link_takes_a_forced_link_from_register_0() {
    for (control, speed) in [
        (0x0000, Some(10)),
        (0x2000, Some(100)),
        (0x0040, Some(1000)),
        (0x2040, None),
    ] {
        for (duplex_bit, duplex) in [(0x0100, Duplex::Full), (0x0000, Duplex::Half)] {
            // Autonegotiation is not complete, which a forced link does not need.
            let words = LinkWords {
                status: 0x7904,
                control: control | duplex_bit,
                ..GIGABIT
            };
            let speed = speed.map(MegabitsPerSecond::new);
            assert_eq!(words.link(), Link::Up(Up::new(speed, Some(duplex))));
        }
    }
}

#[test]
fn read_link_reports_down() {
    for words in [
        // Isolated, with autonegotiation on and off.
        LinkWords {
            control: 0x1400,
            ..GIGABIT
        },
        LinkWords {
            control: 0x0400,
            ..GIGABIT
        },
        // Link bit clear, with autonegotiation on and off.
        LinkWords {
            status: 0x7920,
            ..GIGABIT
        },
        LinkWords {
            status: 0x7920,
            control: 0x2100,
            ..GIGABIT
        },
        // Autonegotiation incomplete.
        LinkWords {
            status: 0x7904,
            ..GIGABIT
        },
    ] {
        assert_eq!(words.link(), Link::Down, "{words:?}");
    }
}

#[test]
fn read_link_reads_a_1000base_x_only_device_as_1000_with_no_duplex() {
    let gigabit_without_duplex = Link::Up(Up::new(Some(MegabitsPerSecond::new(1000)), None));
    for extended in [0x8000, 0x4000] {
        for control in [0x1000, 0x0000] {
            let words = LinkWords {
                status: BARE_STATUS,
                control,
                advertisement: 0,
                partner: 0,
                extended,
                ..GIGABIT
            };
            assert_eq!(words.link(), gigabit_without_duplex);
        }
        let incomplete = LinkWords {
            status: 0x0104,
            extended,
            ..GIGABIT
        };
        assert_eq!(incomplete.link(), Link::Down);
    }
}

#[test]
fn another_ability_defeats_the_1000base_x_rule() {
    let base = LinkWords {
        status: BARE_STATUS,
        control: 0x0100,
        extended: 0xc000,
        ..GIGABIT
    };
    // Each of the seven ability bits of register 1.
    for bit in 9..=15 {
        let words = LinkWords {
            status: BARE_STATUS | (1 << bit),
            ..base
        };
        assert_eq!(words.link(), up(10, Duplex::Full), "bit {bit}");
    }
    // Either 1000BASE-T ability of register 15.
    for extended in [0xe000, 0xd000] {
        let words = LinkWords { extended, ..base };
        assert_eq!(words.link(), up(10, Duplex::Full));
    }
    // No 1000BASE-X ability, and no extended status bit.
    let words = LinkWords {
        extended: 0,
        ..base
    };
    assert_eq!(words.link(), up(10, Duplex::Full));
    let words = LinkWords {
        status: 0x0024,
        ..base
    };
    assert_eq!(words.decoded(), up(10, Duplex::Full));
}

#[test]
fn read_link_reads_the_registers_in_order() {
    assert_eq!(GIGABIT.registers_read(), [1, 1, 0, 4, 5, 15, 9, 10]);
    let without_extended_status = LinkWords {
        status: 0x7824,
        ..GIGABIT
    };
    assert_eq!(without_extended_status.registers_read(), [1, 1, 0, 4, 5]);
    let without_1000base_t = LinkWords {
        extended: 0xc000,
        ..GIGABIT
    };
    assert_eq!(without_1000base_t.registers_read(), [1, 1, 0, 4, 5, 15]);
}

#[test]
fn read_link_takes_the_current_status_read() {
    let mut fake = FakeBus {
        latched_status: Some(0),
        ..GIGABIT.bus()
    };
    let link = read_link(&mut fake, bus_address(3));
    assert_eq!(link, Ok(up(1000, Duplex::Full)));
}

#[test]
fn read_link_stops_at_the_first_failed_read() {
    for call in 1..=8 {
        let mut fake = FakeBus {
            failing_call: Some(call),
            ..GIGABIT.bus()
        };
        assert_eq!(read_link(&mut fake, bus_address(3)), Err(Failure(call)));
        assert_eq!(fake.calls.len(), call);
    }
}
