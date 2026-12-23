//! The Kani proof of the link decode. It states what the decode returns from the raw register words
//! and literal bit masks, so that a wrong bit position in an accessor fails it.

// The standard library's macros are the ones Kani prints an assertion's message from; with those of
// `core` it prints a placeholder.
extern crate std;
use std::{assert, panic};

use ethernet_link_state::{Duplex, Link, MegabitsPerSecond};

use crate::link::link_from_registers;
use crate::registers::{
    AutonegotiationAdvertisement, AutonegotiationLinkPartnerAbility, BasicModeControl,
    BasicModeStatus, Control1000BaseT, ExtendedStatus, Status1000BaseT,
};

/// The seven register words, as the device answers them.
#[derive(Clone, Copy)]
struct Words {
    status: u16,
    control: u16,
    advertisement: u16,
    partner: u16,
    extended: u16,
    control_1000base_t: u16,
    status_1000base_t: u16,
}

impl Words {
    fn is_autonegotiating(self) -> bool {
        self.control & 0x1000 != 0
    }

    fn has_only_1000base_x(self) -> bool {
        self.status & 0x0100 != 0
            && self.extended & 0xc000 != 0
            && self.extended & 0x3000 == 0
            && self.status & 0xfe00 == 0
    }

    fn has_gigabit_registers(self) -> bool {
        self.status & 0x0100 != 0 && self.extended & 0x3000 != 0
    }

    fn common(self) -> u16 {
        self.advertisement & self.partner
    }

    fn is_gigabit_full(self) -> bool {
        self.has_gigabit_registers()
            && self.control_1000base_t & 0x0200 != 0
            && self.status_1000base_t & 0x0800 != 0
    }

    fn is_gigabit_half(self) -> bool {
        self.has_gigabit_registers()
            && self.control_1000base_t & 0x0100 != 0
            && self.status_1000base_t & 0x0400 != 0
    }

    fn has_no_gigabit(self) -> bool {
        !self.is_gigabit_full() && !self.is_gigabit_half()
    }
}

/// What holds of a link with autonegotiation off.
fn check_forced(words: Words, speed: Option<MegabitsPerSecond>, duplex: Option<Duplex>) {
    let expected_duplex = if words.control & 0x0100 != 0 {
        Duplex::Full
    } else {
        Duplex::Half
    };
    assert!(
        duplex == Some(expected_duplex),
        "a forced link takes its duplex from register 0"
    );
    let expected_speed = match words.control & 0x2040 {
        0x0000 => Some(MegabitsPerSecond::new(10)),
        0x2000 => Some(MegabitsPerSecond::new(100)),
        0x0040 => Some(MegabitsPerSecond::new(1000)),
        _ => None,
    };
    assert!(
        speed == expected_speed,
        "a forced link takes its speed from register 0"
    );
}

/// What holds of a negotiated link: its speed and duplex are the highest common ability.
fn check_negotiated(words: Words, speed: Option<MegabitsPerSecond>, duplex: Option<Duplex>) {
    let (Some(speed), Some(duplex)) = (speed, duplex) else {
        panic!("a negotiated link has a speed and a duplex");
    };
    let common = words.common();
    let justified = match (speed.get(), duplex == Duplex::Full) {
        (1000, true) => words.is_gigabit_full(),
        (1000, false) => words.is_gigabit_half() && !words.is_gigabit_full(),
        (100, true) => words.has_no_gigabit() && common & 0x0100 != 0,
        (100, false) => words.has_no_gigabit() && common & 0x0100 == 0 && common & 0x0280 != 0,
        (10, true) => words.has_no_gigabit() && common & 0x0380 == 0 && common & 0x0040 != 0,
        (10, false) => words.has_no_gigabit() && common & 0x03c0 == 0 && common & 0x0020 != 0,
        _ => false,
    };
    assert!(
        justified,
        "a negotiated link is the highest ability both ends share"
    );
}

/// What holds of a link that is up.
fn check_up(words: Words, speed: Option<MegabitsPerSecond>, duplex: Option<Duplex>) {
    assert!(
        words.status & 0x0004 != 0,
        "an up link has its link bit set"
    );
    assert!(words.control & 0x0400 == 0, "an up link is not isolated");
    if words.is_autonegotiating() {
        assert!(
            words.status & 0x0020 != 0,
            "an up link with autonegotiation on has finished it"
        );
    }
    if words.has_only_1000base_x() {
        assert!(
            speed == Some(MegabitsPerSecond::new(1000)) && duplex.is_none(),
            "a 1000BASE-X-only device reads 1000 with no duplex"
        );
    } else if words.is_autonegotiating() {
        check_negotiated(words, speed, duplex);
    } else {
        check_forced(words, speed, duplex);
    }
}

/// What holds of a link that is down: the registers give a reason, so no link they justify is
/// missed.
fn check_down(words: Words) {
    assert!(
        words.status & 0x0004 == 0
            || words.control & 0x0400 != 0
            || (words.is_autonegotiating() && words.status & 0x0020 == 0)
            || (!words.has_only_1000base_x()
                && words.is_autonegotiating()
                && words.has_no_gigabit()
                && words.common() & 0x03e0 == 0),
        "a down link has a reason in the registers"
    );
}

/// Whatever the seven registers hold, the decode returns the link they stand for and does not
/// panic. It covers the decode alone: not the reads of `read_link`, not the access window and not
/// hardware.
///
/// Falsification: replayable `falsifications/verification.a_link_is_decoded_only_from_what_the_registers_say.patch`
#[kani::proof]
fn a_link_is_decoded_only_from_what_the_registers_say() {
    let words = Words {
        status: kani::any(),
        control: kani::any(),
        advertisement: kani::any(),
        partner: kani::any(),
        extended: kani::any(),
        control_1000base_t: kani::any(),
        status_1000base_t: kani::any(),
    };
    let link = link_from_registers(
        BasicModeStatus::from_bits(words.status),
        BasicModeControl::from_bits(words.control),
        AutonegotiationAdvertisement::from_bits(words.advertisement),
        AutonegotiationLinkPartnerAbility::from_bits(words.partner),
        ExtendedStatus::from_bits(words.extended),
        Control1000BaseT::from_bits(words.control_1000base_t),
        Status1000BaseT::from_bits(words.status_1000base_t),
    );
    match link {
        Link::Up(up) => check_up(words, up.speed(), up.duplex()),
        Link::Down => check_down(words),
        _ => panic!("the decode returns up or down"),
    }
}
