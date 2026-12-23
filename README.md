# ethernet_physical_layer_device

[![check](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/ci.yml?query=branch%3Amain)
[![proofs](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/proofs.yml/badge.svg?branch=main)](https://github.com/partsfoundry/ethernet_physical_layer_device/actions/workflows/proofs.yml?query=branch%3Amain)
[![license](https://img.shields.io/badge/license-%28MIT%20OR%20Apache--2.0%29%20AND%20BSD--2--Clause-blue.svg)](https://github.com/partsfoundry/ethernet_physical_layer_device#license)
[![minimum Rust version](https://img.shields.io/badge/rust-1.88%2B-blue.svg)](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/Cargo.toml)

The registers and the link decode of an Ethernet physical (PHY) layer device. They are the clause
22 registers of IEEE (Institute of Electrical and Electronics Engineers) 802.3, the clause 45
registers that autonegotiation needs, and the decode from those registers to a link's speed and
duplex.

The crate is `no_std` and contains no `unsafe` code. This version holds the bus and register
addresses, typed values for the registers it decodes, a bus interface and typed access to those
registers over it. It has no link decode or proof harness yet;
[issue 2](https://github.com/partsfoundry/ethernet_physical_layer_device/issues/2) adds them.

## EXAMPLES

The example only links the crate:

```rust
use ethernet_physical_layer_device as _;
```

## What is proven

Nothing yet. The crate has no proof harness.

## Building and testing

```sh
cargo build
cargo test
rustup target add aarch64-unknown-none-softfloat riscv64imac-unknown-none-elf x86_64-unknown-none
cargo build --lib --target aarch64-unknown-none-softfloat
cargo build --lib --target riscv64imac-unknown-none-elf
cargo build --lib --target x86_64-unknown-none
```

Run `rustup target add` once, before the first bare-metal build. `cargo test` checks that the
BSD-2-Clause notice in this file and the one in the crate documentation are the same text.

### Running the proofs

Install Kani 0.68.0 first. The setup step downloads a model checker, so it needs network access.

```sh
cargo install --locked kani-verifier --version 0.68.0
cargo kani setup
```

`cargo kani` then prints `No proof harnesses (functions with #[kani::proof]) were found to verify.`
and exits 0, which is the expected answer until the crate has a harness.

## BUGS

- The crate decodes no link yet.
- A clause 45 access that fails partway does not restore register 13. The write of 0 that ends the
  sequence is not sent, so the register can still select the device and function of the failed
  access.
- It is not on crates.io, so a user depends on it by git revision.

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
Version 2.0 (`LICENSE-APACHE`), at your option.

The link decode comes from OpenBSD's `ukphy_status` (`sys/dev/mii/ukphy_subr.c`), which carries the
NetBSD Foundation's BSD-2-Clause license, so its notice is here before the code is:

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
