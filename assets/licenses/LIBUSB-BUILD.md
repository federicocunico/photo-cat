# libusb (macOS)

On macOS photo-cat talks to Fujifilm cameras over USB (RAW conversion in
"Varianti RAW") through libusb 1.0.27, built from source by the Rust crate
`libusb1-sys` 0.7.0 (feature `vendored`) and statically linked into the
application. libusb is licensed under the GNU Lesser General Public License,
version 2.1 or later; its license text is included here.

The corresponding unmodified libusb source code is included alongside the
application under `native-sources/libusb-1.0.27.tar.gz`, and in this repository
under `assets/native-sources-macos/`. Upstream: https://github.com/libusb/libusb

photo-cat itself is open source (MIT OR Apache-2.0). To relink the application
with a modified libusb, replace the sources of the `libusb1-sys` crate (for
example with a `[patch.crates-io]` entry pointing to a local copy) and rebuild
with `make build` from the application source repository.

The Windows and Linux builds do not contain libusb.
