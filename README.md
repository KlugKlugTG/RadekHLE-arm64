# RadekHLE ARM64 improvements

This branch prepares a focused ARM64 contribution for [RadekHLE](https://github.com/RadekParek/RadekHLE).

It adds an architecture-gated A64 register context with a stable C layout and an ARM64 Android build target. The wrapper is intentionally kept separate from the existing A32/Dynarmic execution path until the upstream integration points are confirmed.
