# Upstream PR preparation

The upstream project is `RadekParek/RadekHLE`, whose default branch is `trunk`.

This repository is intentionally a standalone ARM64 work area because the upstream repository is not owned by this account. The `arm64-improvements` branch is ready to be compared against upstream once the complete source snapshot and verified build changes are available.

Current verified scope:

- Android ABI is restricted to `arm64-v8a`.
- Android API level is set to 26.
- The NDK C++ runtime is explicitly `c++_shared`.
- A reproducible `cargo ndk` release-build command is provided.

Before proposing upstream, the changes must be validated with the repository's own Rust/CMake build and Android CI, then submitted as a PR against `RadekParek/RadekHLE:trunk`.
