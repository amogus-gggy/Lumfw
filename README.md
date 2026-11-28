# Lumfw

Freestanding Rust driver for the traditional x86 QEMU fw_cfg interface.
Lumen uses it to load an optional initial RAM filesystem during boot.

The caller owns the device selector and data ports for the lifetime of a
`Firmware` handle. A selected file borrows the handle until reading finishes.
