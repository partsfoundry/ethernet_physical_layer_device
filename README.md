# ethernet_physical_layer_device

[![check](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-%28MIT%20OR%20Apache--2.0%29%20AND%20BSD--2--Clause-blue.svg)](https://github.com/partsfoundry/ethernet_physical_layer_device#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/Cargo.toml)

The registers and the link decode of an Ethernet physical (PHY) layer device. They are the clause
22 registers of IEEE (Institute of Electrical and Electronics Engineers) 802.3, clause 45 register
7.32 (the MultiGBASE-T autonegotiation control 1 register), and the decode from those registers to
a link's speed and duplex.

## What it does

The crate is `no_std` and contains no `unsafe` code. It holds:

- the bus and register addresses, and a typed value for each register it decodes;
- `ManagementDataIo`, the trait a driver implements for its management data input/output (MDIO)
  bus, with typed reads and writes of the registers over it;
- the access window that reaches a clause 45 register through clause 22 registers 13 and 14;
- the link decode, which follows OpenBSD's `ukphy_status`, and `read_link`, which reads a device
  for it and returns an `ethernet_link_state::Link`;
- `physical_layer_device_id`, `is_link_up` and `restart_autonegotiation`.

## EXAMPLES

A program depends on this crate by git revision. It also depends on `ethernet_link_state`, because
this crate does not re-export `Link`, at the release tag this crate pins. Put a commit of `main`
of this repository in place of `<commit>`, or a tag in place of `rev` once there is one:

```toml
[dependencies]
ethernet_physical_layer_device = { git = "https://github.com/partsfoundry/ethernet_physical_layer_device", rev = "<commit>" }
ethernet_link_state = { git = "https://github.com/partsfoundry/ethernet_link_state", tag = "v0.1.0-pre.1" }
```

The interface documentation builds with `cargo doc --no-deps`. docs.rs has no page for this crate
until it is on crates.io.

This bus holds the registers of one device in memory, where a driver's bus would reach the
hardware:

```rust
use core::convert::Infallible;

use ethernet_link_state::{Duplex, Link, MegabitsPerSecond, Up};
use ethernet_physical_layer_device::{
    BasicModeStatus, ClauseTwentyTwoRegister, ManagementDataIo, PhysicalLayerDeviceBusAddress,
    read_link, read_register,
};

struct MemoryBus([u16; 32]);

impl ManagementDataIo for MemoryBus {
    type Error = Infallible;

    fn read(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Infallible> {
        Ok(self.0[usize::from(register.get())])
    }

    fn write(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Infallible> {
        self.0[usize::from(register.get())] = value;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut registers = [0; 32];
    registers[0] = 0x1000; // Autonegotiation is on.
    registers[1] = 0x7924; // The link is up and autonegotiation complete.
    registers[4] = 0x01e1; // This end offers 100 and 10 megabits per second.
    registers[5] = 0x01e1; // So does the other end.
    registers[9] = 0x0300; // This end offers 1000BASE-T.
    registers[10] = 0x0c00; // So does the other end.
    registers[15] = 0x3000; // Registers 9 and 10 hold 1000BASE-T abilities.
    let mut bus = MemoryBus(registers);
    let bus_address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid bus address")?;

    let status: BasicModeStatus = read_register(&mut bus, bus_address)?;
    assert!(status.is_autonegotiation_complete());

    let link = read_link(&mut bus, bus_address)?;
    let gigabit = Up::new(Some(MegabitsPerSecond::new(1000)), Some(Duplex::Full));
    assert_eq!(link, Link::Up(gigabit));
    Ok(())
}
```

This example reads and writes the typed clause 45 register 7.32 through the access window.
`MemoryBus` implements only the clause 22 `read` and `write`, and the provided methods of
`ManagementDataIo` drive registers 13 and 14. `LockedBus` shares the management lines with firmware,
so it overrides the two clause 45 methods to hold its lock across the whole sequence. Each override
calls the inner bus, which does not lock, so nothing takes the lock twice:

```rust
use core::cell::Cell;
use core::convert::Infallible;

use ethernet_physical_layer_device::{
    AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER, AutonegotiationControl1MultiGBaseT,
    ClauseFortyFiveRegister, ClauseTwentyTwoRegister,
    MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER, MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER,
    ManageableDeviceAddress, ManagementDataIo, PhysicalLayerDeviceBusAddress, read_register,
    write_register,
};

/// A bus that decodes the clause 22 access window into one clause 45 register.
struct MemoryBus {
    registers: [u16; 32],
    access_window: u16,
    clause_forty_five: u16,
}

impl MemoryBus {
    fn new() -> Self {
        Self {
            registers: [0; 32],
            access_window: 0,
            clause_forty_five: 0,
        }
    }
}

impl ManagementDataIo for MemoryBus {
    type Error = Infallible;

    fn read(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Infallible> {
        if register == MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER
            && self.access_window & 0xc000 != 0
        {
            Ok(self.clause_forty_five)
        } else {
            Ok(self.registers[usize::from(register.get())])
        }
    }

    fn write(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Infallible> {
        if register == MANAGEABLE_DEVICE_ACCESS_CONTROL_REGISTER {
            self.access_window = value;
        } else if register == MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER
            && self.access_window & 0xc000 != 0
        {
            self.clause_forty_five = value;
        } else {
            self.registers[usize::from(register.get())] = value;
        }
        Ok(())
    }
}

/// A non-reentrant lock shared with firmware.
struct LockGuard<'a>(&'a Cell<bool>);

impl Drop for LockGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

fn lock(locked: &Cell<bool>) -> LockGuard<'_> {
    assert!(!locked.replace(true), "the firmware lock is not reentrant");
    LockGuard(locked)
}

/// A bus that shares the management lines with firmware.
struct LockedBus {
    locked: Cell<bool>,
    inner: MemoryBus,
}

impl ManagementDataIo for LockedBus {
    type Error = Infallible;

    fn read(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Infallible> {
        let _guard = lock(&self.locked);
        self.inner.read(bus_address, register)
    }

    fn write(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Infallible> {
        let _guard = lock(&self.locked);
        self.inner.write(bus_address, register, value)
    }

    fn read_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
    ) -> Result<u16, Infallible> {
        let _guard = lock(&self.locked);
        self.inner
            .read_manageable_device_register(bus_address, device, register)
    }

    fn write_manageable_device_register(
        &mut self,
        bus_address: PhysicalLayerDeviceBusAddress,
        device: ManageableDeviceAddress,
        register: ClauseFortyFiveRegister,
        value: u16,
    ) -> Result<(), Infallible> {
        let _guard = lock(&self.locked);
        self.inner
            .write_manageable_device_register(bus_address, device, register, value)
    }
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut bus = LockedBus {
        locked: Cell::new(false),
        inner: MemoryBus::new(),
    };
    let bus_address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid bus address")?;

    let control: AutonegotiationControl1MultiGBaseT = read_register(&mut bus, bus_address)?;
    assert!(!control.advertises_10gbase_t());

    write_register(&mut bus, bus_address, control.with_10gbase_t(true))?;

    let control: AutonegotiationControl1MultiGBaseT = read_register(&mut bus, bus_address)?;
    assert!(control.advertises_10gbase_t());
    assert_eq!(
        bus.inner.registers[usize::from(MANAGEABLE_DEVICE_ACCESS_ADDRESS_DATA_REGISTER.get())],
        AUTONEGOTIATION_CONTROL_1_MULTIGBASE_T_REGISTER.get()
    );
    assert_eq!(bus.inner.access_window, 0);
    assert!(!bus.locked.get());
    Ok(())
}
```

`physical_layer_device_id` reads registers 2 and 3 as one identifier. `restart_autonegotiation`
writes register 0 with autonegotiation enabled and restarted, power-down and isolation clear, and
every other bit as read:

```rust
use core::convert::Infallible;

use ethernet_physical_layer_device::{
    BasicModeControl, ClauseTwentyTwoRegister, ManagementDataIo, PhysicalLayerDeviceBusAddress,
    physical_layer_device_id, read_register, restart_autonegotiation,
};

struct MemoryBus([u16; 32]);

impl ManagementDataIo for MemoryBus {
    type Error = Infallible;

    fn read(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
    ) -> Result<u16, Infallible> {
        Ok(self.0[usize::from(register.get())])
    }

    fn write(
        &mut self,
        _bus_address: PhysicalLayerDeviceBusAddress,
        register: ClauseTwentyTwoRegister,
        value: u16,
    ) -> Result<(), Infallible> {
        self.0[usize::from(register.get())] = value;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut registers = [0; 32];
    registers[0] = 0x0d00; // Powered down and isolated, with full duplex selected.
    registers[2] = 0x4f51; // The high half of the identifier.
    registers[3] = 0xe91b; // The low half.
    let mut bus = MemoryBus(registers);
    let bus_address = PhysicalLayerDeviceBusAddress::new(0).ok_or("0 is a valid bus address")?;

    let id = physical_layer_device_id(&mut bus, bus_address)?;
    assert_eq!(id.to_bits(), 0x4f51_e91b);
    assert_eq!(id.organizationally_unique_id(), 0x00c8_2b5e);
    assert_eq!(id.model_number(), 0x11);
    assert_eq!(id.revision_number(), 0xb);

    restart_autonegotiation(&mut bus, bus_address)?;
    let control: BasicModeControl = read_register(&mut bus, bus_address)?;
    assert!(control.is_autonegotiation_enabled());
    assert!(control.is_autonegotiation_restart_in_progress());
    assert!(!control.is_powered_down());
    assert!(!control.is_isolated());
    assert!(control.is_full_duplex());
    Ok(())
}
```

## What is proven

One Kani harness, `a_link_is_decoded_only_from_what_the_registers_say`, checks the link decode over
every value of the seven register words it takes. It states what the decode returns from the raw
words and literal bit masks, so that a wrong bit position in an accessor fails it:

- A link is up only when register 1 reports the link, register 0 does not isolate the device, and
  autonegotiation, if it is on, is complete.
- A device whose abilities are 1000BASE-X and no other reads 1000 megabits per second with no
  duplex.
- For any other device, with autonegotiation off, the speed and duplex are those register 0
  selects, and the reserved speed selection reads as an unknown speed.
- For any other device, with autonegotiation on, the speed and duplex are the highest ability both
  ends share, and a gigabit needs register 15 to report 1000BASE-T.
- A link is down only when the registers give a reason, so the decode misses no link they justify.
- The decode does not panic for any input.

The proof covers the decode only. It does not cover the order or number of the bus reads in
`read_link`, the access window sequence, the accessors the decode does not call, or anything about
hardware. Tests cover the reads and the window.

## Building and testing

Install Rust with `rustup` from [rustup.rs](https://rustup.rs). `cargo test` also needs a C
toolchain for the host linker, for example `apt-get install -y build-essential` on Debian and
Ubuntu; `cargo build` does not.

```sh
cargo build
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

Run `rustup target add` once, before the first bare-metal build. `cargo test` runs the examples
above and checks that the BSD-2-Clause notice in this file and the one in the crate documentation
are the same text.

### Running the proofs

Install Kani 0.68.0 first. The setup step downloads a model checker and installs the
`nightly-2026-08-21` Rust toolchain through rustup, so it needs network access and disk space for
both. Kani's directory holds about 485 megabytes after setup.

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
cargo kani
```

Measure the run with `/usr/bin/time -v cargo kani`; on Ubuntu the `time` package provides the
command. With Kani's own build directory empty, one run on 64-bit x86 Linux measured 2.2 seconds
and a peak resident set of 165,384 kilobytes (about 160 mebibytes). A later run in a clean Ubuntu
24.04 container measured 2.15 seconds and 203,476 kilobytes (about 199 mebibytes).

To run the one harness, give its full path, since `--exact` refuses a bare name:

```sh
cargo kani --harness verification::a_link_is_decoded_only_from_what_the_registers_say --exact
```

A passing run prints a `use of an unstable feature` warning and lines that start
`aborting path on assume(false)`. Both are harmless. The answer is the last line,
`Complete - 1 successfully verified harnesses, 0 failures, 1 total.`

### Running the falsification patch

The patch in `falsifications/` removes the isolation condition from the decode, to show that the
proof notices:

```sh
patch -p1 --no-backup-if-mismatch < falsifications/verification.a_link_is_decoded_only_from_what_the_registers_say.patch
cargo kani --output-format terse --harness verification::a_link_is_decoded_only_from_what_the_registers_say --exact
git checkout -- src/link.rs
```

The harness then fails, and the run prints:

```text
Checking harness verification::a_link_is_decoded_only_from_what_the_registers_say...

VERIFICATION RESULT:
 ** 1 of 91 failed
Failed Checks: "an up link is not isolated"
 File: "src/verification.rs", line 116, in verification::check_up

VERIFICATION:- FAILED
Verification Time: 0.7118913s

Manual Harness Summary:
Verification failed for - verification::a_link_is_decoded_only_from_what_the_registers_say
Complete - 0 successfully verified harnesses, 1 failures, 1 total.
```

## BUGS

- The crate holds back bits 15 and 14 of register 7.32, and all of register 7.33.
- Registers 7, 8, 11 and 12 are absent.
- So are the 1000BASE-X layouts of registers 4 and 5 and the 100BASE-T2 layout of registers 9
  and 10.
- `Link` carries no flow control, leader or follower role, or loopback.
- While the crate holds back register 7.33, the speed of a MultiGBASE-T link comes from a register
  of the driver's own. `read_link` reads no clause 45 register, so on such a link it returns `Down`
  or `Up` with a speed of at most 1000 megabits per second from the clause 22 base page and
  registers 9 and 10. A caller must not use that speed for a link that can run faster.
- There is no search for a device on the bus, no soft reset and no advertisement helper.
- A clause 45 access that fails partway does not restore register 13. The write of 0 that ends the
  sequence is not sent, so the register can still select the device and function of the failed
  access.
- It is not on crates.io, so a user depends on it by git revision.

## How it differs from other crates

This compares with `ieee802_3_miim` 0.10.0, read from its published source. The version and the
date of the reading are in
[compared-crates.toml](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/docs/compared-crates.toml).

- Its bus reads return a `u16` and its writes return nothing, so a failed access has no error to
  return. Here the bus has an error type, and each function returns the first error.
- Its `get_link_state` returns a reason when there is no link, such as no matching technology. Here
  a link that is down carries no reason.
- To determine a link it reads register 1 once, and it does not test the isolation bit of register
  0 or read register 15. It takes the gigabit registers when register 1 reports extended status and
  register 6 reports that the link partner can send next pages.
- With autonegotiation off and both speed selection bits set, its `get_link_config` panics. Here the
  link is up with an unknown speed.
- Its clause 45 access through registers 13 and 14 ends at the data access. Here a last write of 0
  to register 13 ends it.
- It has a soft reset and helpers that set the advertisement, which this crate does not.
- Its published source has no Kani harness.

## Minimum Rust version

Rust 1.88. To check it:

```sh
rustup toolchain install 1.88 --profile minimal
cargo +1.88 test
rustup +1.88 target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo +1.88 build --lib --target aarch64-unknown-none-softfloat
cargo +1.88 build --lib --target riscv64imac-unknown-none-elf
cargo +1.88 build --lib --target x86_64-unknown-none
```

## License

Licensed under either of the MIT license (`LICENSE-MIT`) or the Apache License,
Version 2.0 (`LICENSE-APACHE`), at your option, and the BSD-2-Clause license of the link decode
below, which applies in addition.

The link decode comes from OpenBSD's `ukphy_status` (`sys/dev/mii/ukphy_subr.c`), which carries the
NetBSD Foundation's BSD-2-Clause license, so its notice is here:

```text
SPDX-License-Identifier: BSD-2-Clause

Copyright (c) 1998 The NetBSD Foundation, Inc.
All rights reserved.

This code is derived from software contributed to The NetBSD Foundation
by Jason R. Thorpe of the Numerical Aerospace Simulation Facility,
NASA Ames Research Center, and by Frank van der Linden.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions
are met:
1. Redistributions of source code must retain the above copyright
   notice, this list of conditions and the following disclaimer.
2. Redistributions in binary form must reproduce the above copyright
   notice, this list of conditions and the following disclaimer in the
   documentation and/or other materials provided with the distribution.

THIS SOFTWARE IS PROVIDED BY THE NETBSD FOUNDATION, INC. AND CONTRIBUTORS
``AS IS'' AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED
TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR
PURPOSE ARE DISCLAIMED.  IN NO EVENT SHALL THE FOUNDATION OR CONTRIBUTORS
BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
POSSIBILITY OF SUCH DAMAGE.
```
