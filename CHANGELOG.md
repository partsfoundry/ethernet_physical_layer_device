# Changelog

Dates are UTC. One line per release, what changed and why, so a reader of the diff has the
sentence beside it.

## 0.1.0-pre.1

- First version: the register types and their accessors. It reaches clause 45 registers, with
  the 7.32 types. It has the bus trait and typed helpers. It has the link decode. A Kani harness
  proves the decode.

## BUGS

- The template's lag check guards the CI pin, not this file; a change that matters to a user of
  the crate belongs in a release line here.
