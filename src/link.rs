//! The decode from the registers of an Ethernet physical (PHY) layer device to a link's speed and
//! duplex.
//!
//! It follows OpenBSD's `ukphy_status` (`sys/dev/mii/ukphy_subr.c`), whose notice the crate
//! documentation carries. It never panics.

use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};

use crate::registers::{
    AutonegotiationAdvertisement, AutonegotiationLinkPartnerAbility, BasicModeControl,
    BasicModeStatus, Control1000BaseT, ExtendedStatus, Status1000BaseT,
};

/// The link that the seven registers stand for. A register the caller has no reason to read is
/// the word 0.
pub(crate) const fn link_from_registers(
    status: BasicModeStatus,
    control: BasicModeControl,
    advertisement: AutonegotiationAdvertisement,
    partner: AutonegotiationLinkPartnerAbility,
    extended: ExtendedStatus,
    control_1000base_t: Control1000BaseT,
    status_1000base_t: Status1000BaseT,
) -> Link {
    if !status.has_link_stayed_up_since_last_read() || control.is_isolated() {
        return Link::Down;
    }
    if control.is_autonegotiation_enabled() && !status.is_autonegotiation_complete() {
        return Link::Down;
    }
    if reports_only_1000base_x(status, extended) {
        return Link::Up(Up::new(Some(MegabitsPerSecond::new(1000)), None));
    }
    if !control.is_autonegotiation_enabled() {
        return forced_link(control);
    }
    highest_common_ability(
        advertisement,
        partner,
        has_1000base_t_registers(status, extended),
        control_1000base_t,
        status_1000base_t,
    )
}

/// Whether the device's abilities are 1000BASE-X and no other speed.
const fn reports_only_1000base_x(status: BasicModeStatus, extended: ExtendedStatus) -> bool {
    status.supports_extended_status()
        && (extended.supports_1000base_x_full_duplex()
            || extended.supports_1000base_x_half_duplex())
        && !extended.supports_1000base_t_full_duplex()
        && !extended.supports_1000base_t_half_duplex()
        && !status.supports_100base_t4()
        && !status.supports_100base_x_full_duplex()
        && !status.supports_100base_x_half_duplex()
        && !status.supports_100base_t2_full_duplex()
        && !status.supports_100base_t2_half_duplex()
        && !status.supports_10_megabits_per_second_full_duplex()
        && !status.supports_10_megabits_per_second_half_duplex()
}

/// Whether [`CONTROL_1000BASE_T_REGISTER`](crate::CONTROL_1000BASE_T_REGISTER) and
/// [`STATUS_1000BASE_T_REGISTER`](crate::STATUS_1000BASE_T_REGISTER) hold 1000BASE-T abilities,
/// which can give a gigabit link.
pub(crate) const fn has_1000base_t_registers(
    status: BasicModeStatus,
    extended: ExtendedStatus,
) -> bool {
    status.supports_extended_status()
        && (extended.supports_1000base_t_full_duplex()
            || extended.supports_1000base_t_half_duplex())
}

/// The link with autonegotiation off: the speed and duplex that
/// [`BASIC_MODE_CONTROL_REGISTER`](crate::BASIC_MODE_CONTROL_REGISTER) selects.
const fn forced_link(control: BasicModeControl) -> Link {
    let speed = match control.speed_selection() {
        Some(selection) => Some(selection.megabits_per_second()),
        None => None,
    };
    let duplex = if control.is_full_duplex() {
        Duplex::Full
    } else {
        Duplex::Half
    };
    Link::Up(Up::new(speed, Some(duplex)))
}

/// The link with autonegotiation on: the first ability, from the highest, that both ends share.
const fn highest_common_ability(
    advertisement: AutonegotiationAdvertisement,
    partner: AutonegotiationLinkPartnerAbility,
    has_1000base_t: bool,
    control_1000base_t: Control1000BaseT,
    status_1000base_t: Status1000BaseT,
) -> Link {
    let (speed, duplex) = if has_1000base_t
        && control_1000base_t.advertises_1000base_t_full_duplex()
        && status_1000base_t.link_partner_supports_1000base_t_full_duplex()
    {
        (1000, Duplex::Full)
    } else if has_1000base_t
        && control_1000base_t.advertises_1000base_t_half_duplex()
        && status_1000base_t.link_partner_supports_1000base_t_half_duplex()
    {
        (1000, Duplex::Half)
    } else if advertisement.advertises_100base_tx_full_duplex()
        && partner.link_partner_supports_100base_tx_full_duplex()
    {
        (100, Duplex::Full)
    } else if (advertisement.advertises_100base_t4() && partner.link_partner_supports_100base_t4())
        || (advertisement.advertises_100base_tx_half_duplex()
            && partner.link_partner_supports_100base_tx_half_duplex())
    {
        (100, Duplex::Half)
    } else if advertisement.advertises_10base_t_full_duplex()
        && partner.link_partner_supports_10base_t_full_duplex()
    {
        (10, Duplex::Full)
    } else if advertisement.advertises_10base_t_half_duplex()
        && partner.link_partner_supports_10base_t_half_duplex()
    {
        (10, Duplex::Half)
    } else {
        return Link::Down;
    };
    Link::Up(Up::new(Some(MegabitsPerSecond::new(speed)), Some(duplex)))
}
