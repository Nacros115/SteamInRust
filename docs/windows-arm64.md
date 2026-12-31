# Windows on ARM (ARM64)

SteamInRust can be built as a native ARM64 Windows app. Tested on a Radxa
Dragon Q6A (Qualcomm QCM6490, Adreno 7c+ Gen 3 driver, Windows 11 ARM64):
setup, sign-in and the library work. Starting games has not been tested yet.

## What is different from x64

- **Drawing:** Direct3D 12 through wgpu instead of OpenGL. The x64 build stops
  with `egui_glow requires opengl 2.0+` on a PC whose driver has no OpenGL 2.
  `STEAMINRUST_RENDERER=glow` brings OpenGL back, and `WGPU_BACKEND` picks
  another wgpu backend.
- **Updates:** off. Releases only carry x64 setups, which would replace the
  ARM64 app with an emulated one.
- **Voice:** Opus is built without NEON code, which it can't detect with MinGW
  compilers.
- **`steamclient*.dll`:** stay x64 and x86. Games load them, and games are x64
  or x86 programs that Windows emulates. Take them from the release of the
  same version.

## Build

Target: `aarch64-pc-windows-gnullvm`, with
[llvm-mingw](https://github.com/mstorsjo/llvm-mingw) in `PATH`, plus `cmake`
and `ninja`. From Linux:

```bash
rustup target add aarch64-pc-windows-gnullvm

export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_LINKER=aarch64-w64-mingw32-clang
export CARGO_TARGET_AARCH64_PC_WINDOWS_GNULLVM_RUSTFLAGS="-Ctarget-feature=+crt-static"
export CC_aarch64_pc_windows_gnullvm=aarch64-w64-mingw32-clang
export CXX_aarch64_pc_windows_gnullvm=aarch64-w64-mingw32-clang++
export AR_aarch64_pc_windows_gnullvm=llvm-ar
export WINDRES=aarch64-w64-mingw32-windres CMAKE_GENERATOR=Ninja

cargo build --release --target aarch64-pc-windows-gnullvm -p steam-rs
```

The tested build used Ubuntu's Rust 1.97.1 with a standard library built from
source, and `CARGO_PROFILE_RELEASE_LTO=off`.

For the setup, zip `steam-rs.exe`, the three `steamclient*.dll`, `LICENSE` and
`README.md`, then:

```bash
SIR_PAYLOAD=/path/to/payload.zip \
  cargo build --release --target aarch64-pc-windows-gnullvm -p installer
```
