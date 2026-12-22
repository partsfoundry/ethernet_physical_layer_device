//! The registers and the link decode of an Ethernet physical (PHY) layer device.
//!
//! The registers are the clause 22 registers of IEEE (Institute of Electrical and Electronics
//! Engineers) 802.3 and the clause 45 registers that autonegotiation needs, and the decode goes
//! from those registers to a link's speed and duplex. The crate is `no_std` and contains no
//! `unsafe` code. It has no public item yet. This version holds the package, its licenses and its
//! checks, and
//! [issue 2](https://github.com/partsfoundry/ethernet_physical_layer_device/issues/2) adds the
//! registers and the decode.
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

#[cfg(test)]
mod tests {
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
}
