//! The tests, written against the literal bit positions of the standard's register tables.

use ethernet_link_state::MegabitsPerSecond;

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
        AutonegotiationControl1MultiGBaseT
    );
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
        AutonegotiationControl1MultiGBaseT::LOCATION,
        RegisterLocation::ManageableDevice(
            ManageableDeviceAddress::new(7).unwrap(),
            ClauseFortyFiveRegister::new(32),
        )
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
