# ARM64 contribution plan

The upstream repository already contains an AArch64 Dynarmic wrapper and Android packaging restricted to `arm64-v8a`. The safest first contribution is therefore build reproducibility rather than a speculative CPU rewrite.

## Proposed upstream change

- Keep the Android ABI explicitly set to `arm64-v8a`.
- Make the native C++ standard, STL, exception, and RTTI settings explicit for the wrapper.
- Provide a documented `cargo ndk` command for an Android ARM64 release build.
- Validate with the repository’s existing CI and Android packaging workflow before opening the upstream pull request.

## Follow-up investigation

- Run the build on an ARM64 Android device or an ARM64 CI runner.
- Compare Dynarmic feature detection and generated code on ARM64 hosts.
- Only then adjust runtime feature flags or CPU-specific tuning, with benchmarks and a fallback path.
