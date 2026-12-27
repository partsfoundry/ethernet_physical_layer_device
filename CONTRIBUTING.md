# Contributing

Issues first: the bug report and feature request forms are the front door, and blank issues are
off so a report lands in a shape somebody can act on. Changes go through pull requests; the
shared workflows are the gate, and a red job names its own fix.

## Who contributes

Outside contributions are welcome and are reviewed by what the diff does and what the proofs say.
Contributors may use any tools they like. Whether to say which is up to the author; the project
neither requires nor forbids it.

## Before you open a pull request

Run the build and tests in the README's [Building and testing](README.md#building-and-testing)
section, and add its bare-metal targets before the first cross-build. For a proof change, run
[Running the proofs](README.md#running-the-proofs) and [Running the falsification
patch](README.md#running-the-falsification-patch) from the README too.

Install the tools that the gates need, once:

```sh
cargo install --locked cargo-deny cargo-machete typos-cli
```

Run these gates from the crate root before you push, and fix every failure:

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps
cargo deny --config deny.toml --all-features check advisories bans licenses sources
cargo machete
typos --config _typos.toml .
```

The pull request runs the shared `check` workflow from
[`.github/workflows/ci.yml`](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/.github/workflows/ci.yml)
and the shared `proofs` workflow from
[`.github/workflows/proofs.yml`](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/.github/workflows/proofs.yml).
Each calls the workflow of the same name in
[partsfoundry/crate-workflows](https://github.com/partsfoundry/crate-workflows), the template, at the
commit on its `uses:` line. To run a template helper, clone the template beside this crate and check
out that commit:

```sh
git clone https://github.com/partsfoundry/crate-workflows ../crate-workflows
git -C ../crate-workflows checkout <commit>
python3 ../crate-workflows/helpers/standalone.py --manifest-dir . --allow-unpublished
```

The `standalone` job of `check.yml` reads the crate's files, manifest, vocabulary, rustfmt
channel, README headings and prose. The last command above runs its first check.

## What the gates will ask of a change

- The crate stays `no_std`-friendly, licensed `(MIT OR Apache-2.0) AND BSD-2-Clause` (the
  BSD-2-Clause notice comes from the link decode, as [License](README.md#license) says), and free
  of vocabulary from any other tree (the `standalone` job reads for it).
- A proof harness carries a falsification patch, or a reason of at least 200 characters that it
  cannot. Each hunk of a patch has a `Region:` line in its prose head, `Region: <hunk> <path>
  <item> sha256:<digest>`, where the digest is SHA-256 over the hunk's pre-image: its context and
  removed lines, in file order, each terminated by one LF, inside the named item. `proofs.yml` sets
  `require-falsification-regions: true`, so a missing or changed region fails the check. After you
  change the source a patch replaces (such as `link_from_registers`), regenerate the patch from the
  crate root with the template clone above:

  ```sh
  python3 ../crate-workflows/helpers/falsify.py --record verification::a_link_is_decoded_only_from_what_the_registers_say
  ```

  This writes the `Region:` lines and hunk numbers from the source and replays the harness to
  confirm that the patch still turns it red; `--no-replay` skips the replay. If a line of the hunk
  changed, first save the new weakening as a unified diff and pass it with `--weakening <file>`.
- A dependency new to the graph holds the pull request until a maintainer approves it, and so does a
  breaking change against the last release. The [hold
  check](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/.github/workflows/hold.yml)
  stays red until the maintainer clears the hold.
- Standing approval: `libfuzzer-sys` 0.4 is approved in advance as a dependency of the unpublished
  `fuzz/` crate (the cargo-fuzz layout) of any crate repository of this organization, and nowhere
  else, and so is that crate's path dependency on the crate it tests. A crate's own `Cargo.toml`
  never gets it. The
  [labeler](https://github.com/partsfoundry/ethernet_physical_layer_device/blob/main/.github/workflows/label.yml)
  skips both only in a `fuzz/Cargo.toml` whose package sets
  `publish = false` and `[package.metadata] cargo-fuzz = true`, for `libfuzzer-sys` from crates.io at a
  requirement inside 0.4 and a path dependency on `..` named as that crate; any other dependency
  there holds the pull request like the rest. Its license, `(MIT OR Apache-2.0) AND` the
  National Center for Supercomputing Applications (NCSA) license, needs no `deny.toml` exception
  while `fuzz/` is a workspace of its own, because the supply-chain job reads the crate's manifest only.

## Git hooks

The repository keeps optional hooks in `.githooks/`. Enable them in your checkout with:

    git config core.hooksPath .githooks

Turn them off again with `git config --unset core.hooksPath`.

With them enabled, `commit-msg` requires a `Co-Authored-By:` trailer with a non-empty value on a
commit made from a shell where `CLAUDECODE=1`, `OPENCODE=1` or `HERMES_SESSION_ID` is set, and
leaves a commit with none of them set untouched; a merge commit is exempt. The `pre-commit`,
`pre-merge-commit` and `pre-push` hooks refuse a commit, merge or push in a worktree whose open pull
request names another lane owner than the worktree's `lane.owner`; they allow where `lane.owner` is
unset, as in a contributor's checkout. The hooks run only in your local checkout, and no pull
request check depends on them.

## Fuzzing

No fuzz target applies: the crate parses no byte buffer. Its inputs are integers of fixed width
(register numbers, register words and the device identifier), typed values and flags, and the
caller's own `ManagementDataIo` bus. A Kani harness proves the link decode over every value of the
seven registers it takes. A driver that parses bytes into register words keeps the fuzz target for
that parser.
