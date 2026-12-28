# psuctrl

A small rust-based tool for controlling PSUs.

This is a small project to learn Rust.

This tool can be used via the command line. Run `psuctrl --help` for more information.

If started without arguments, it will launch in GUI mode.

Currently only supports [Manson HCS-33xx](https://www.mansonpower.com/storage/media/Documents/7673-3300-0017_20240306_Approved.pdf). There are many identical-looking models from different manufacturers.
Probably these work as well, but I haven't tested them.

> **Note:** This is just a personal learning project.
> It is still WIP and may contain bugs.
> This tool is not intended to be used in production.

Used crates:
- [clap](https://github.com/clap-rs/clap)
- [serialport](https://github.com/serial-rs/serialport)
- [slint](https://slint.dev/)
