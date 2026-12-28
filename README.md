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

## Help
````console
>psuctrl --help 
If run without arguments, the program will start in GUI mode.

Usage: psuctrl.exe [OPTIONS] [COMMAND]

Commands:
  switch-on            Switch the power supply on
  switch-off           Switch the power supply off
  is-on                Check if the power supply is on
  get-preset-voltage   Get the preset voltage
  get-preset-current   Get the preset current
  get-actual-voltage   Get the actual voltage
  get-actual-current   Get the actual current
  get-maximum-voltage  Get the maximum voltage
  get-maximum-current  Get the maximum current
  get-mode             Get the currently active mode (CC/CV)
  set-voltage          Set the preset voltage
  set-current          Set the preset current
  help                 Print this message or the help of the given subcommand(s)

Options:
  -p, --port <PORT>
          The serial port to use
          
          [default: ""]

  -h, --help
          Print help (see a summary with '-h')

  -V, --version
          Print version
````