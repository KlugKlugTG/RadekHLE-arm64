# ARM64 build notes

The upstream `RadekParek/RadekHLE` tree already contains an Android Gradle configuration selecting `arm64-v8a`, and its Rust/C++ Dynarmic wrapper is built through CMake. The useful upstream contribution should therefore focus on reproducibility and validation rather than adding a second CPU backend.

This staging branch records the Android NDK defaults and a `cargo ndk` release-build entry point. It has not been compiled in this environment because the workspace shell became unavailable during the analysis, so no claim of a passing build is made.
