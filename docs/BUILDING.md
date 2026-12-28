# Building

Every build needs a `.env` file in the repository root (never commit it):
```
SERVER_HOSTNAME=
SERVER_PORT=0
```
An empty hostname hides the cloud connection methods. Set your own rendezvous server to enable them.

## Windows
Needs Rust stable (MSVC), LLVM/Clang (for bindgen; CI uses 11) and the MSVC build tools.
```
cargo test -p yourcontrols -p yourcontrols-net -p yourcontrols-server
cargo build --release -p yourcontrols
python scripts/package.py
```
Put the repository root on `PATH` when testing so `SimConnect.dll` is found. These Windows commands have **not been run**; `.github/workflows/build.yml` runs them (start it from the Actions tab, or open a pull request). Do not use `cargo build --workspace`: `yourcontrols-hoster` does not compile.

## Cross-compiling from Linux
This produced the current test build (Ubuntu 24.04, `rustc-1.97`, `cargo-1.97`, `rust-1.97-src`, `g++-mingw-w64-x86-64`, `libclang-dev`). It is a workaround for machines without rustup's Windows target:

1. Copy `/usr/lib/rust-1.97/lib/rustlib/src/rust/library` somewhere writable. Append to its `std/Cargo.toml` and `backtrace/Cargo.toml`:
   ```
   [target.'cfg(windows)'.dependencies.windows-link]
   path = "../windows_link"
   ```
2. In a shim folder, create `ShellScalingApi.h` containing `#include <shellscalingapi.h>`, and copy `libsrc/lib/SimConnect.lib` from the `simconnect` crate as `libSimConnect.a`.
3. Set `RUSTC_BOOTSTRAP=1`, `__CARGO_TESTS_ONLY_SRC_ROOT=<copy>`, `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc`, `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS="-L native=<shim>"`, `CFLAGS_x86_64_pc_windows_gnu` and `CXXFLAGS_x86_64_pc_windows_gnu` to `-I<shim>`, and `BINDGEN_EXTRA_CLANG_ARGS_x86_64_pc_windows_gnu="--target=x86_64-w64-mingw32 -I/usr/x86_64-w64-mingw32/include -x c++"`.
4. `cargo build --release -p yourcontrols --target x86_64-pc-windows-gnu -Zbuild-std=std,panic_abort`
5. `python3 scripts/package.py --exe <target>/x86_64-pc-windows-gnu/release/FlightSync.exe`

The cross build has no executable icon.

## Interface
The default web view is MSHTML (IE11), so `web/*.js` must stay ES5. Test with `python scripts/gui_test.py` (needs Playwright and Chromium). The `edge` feature is not built by CI.
