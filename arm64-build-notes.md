# ARM64 build notes

The upstream Android project already selects `arm64-v8a` in Gradle. This contribution branch makes the native NDK defaults explicit and adds a reproducible release-build entry point.

The Dynarmic AArch64 wrapper is already present, so runtime changes are intentionally not guessed without an ARM64 runner or device benchmark. The next upstream-facing step is to run the Android release workflow and verify the produced APK on a real ARM64 device.
