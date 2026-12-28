mod cli;
mod controller;
mod powersupplies;

use crate::powersupplies::{find_hcs33xx_serialport, PsuError};
use clap::Parser;
use crate::cli::{Cli, Commands};
use crate::powersupplies::{Hcs33xx, PowerSupply};
use slint::{SharedString};
use std::process::exit;
use crate::controller::run_ui;

fn create_psu(args: &Cli) -> Result<Hcs33xx, PsuError> {
    match args.port.is_empty() {
        false => Hcs33xx::new(args.port.as_str()),
        true => {
            let serial_ports = find_hcs33xx_serialport(serialport::available_ports());
            match serial_ports {
                Some(port) => Hcs33xx::new(port.as_str()),
                None => {
                    eprintln!("No HCS3302 found");
                    exit(1);
                }
            }
        }
    }
}

fn list_serialports() -> Vec<SharedString> {
    println!("Listing serial ports");
    serialport::available_ports()
        .unwrap_or_default()
        .into_iter()
        .map(|p| SharedString::from(p.port_name))
        .collect()
}

fn main() {
    let args = Cli::parse();

    if let Some(command) = &args.command {
        if let Ok(mut psu) = create_psu(&args) {
            match command {
                Commands::SwitchOn => {
                    psu.switch_on().unwrap();
                }
                Commands::SwitchOff => {
                    psu.switch_off().unwrap();
                }
                Commands::IsOn => {
                    match psu.is_on().unwrap() {
                        true => println!("ON"),
                        false => println!("OFF"),
                    };
                }
                Commands::GetPresetVoltage => {
                    let voltage = psu.get_preset_voltage().unwrap();
                    println!("{:.2}V", voltage);
                }
                Commands::GetPresetCurrent => {
                    let voltage = psu.get_preset_current().unwrap();
                    println!("{:.2}A", voltage);
                }
                Commands::GetActualVoltage => {
                    let voltage = psu.get_actual_voltage().unwrap();
                    println!("{:.2}V", voltage);
                }
                Commands::GetActualCurrent => {
                    let voltage = psu.get_actual_current().unwrap();
                    println!("{:.2}A", voltage);
                }
                Commands::GetMaximumVoltage => {
                    let voltage = psu.get_limits().unwrap().max_voltage;
                    println!("{:.2}V", voltage);
                }
                Commands::GetMaximumCurrent => {
                    let current = psu.get_limits().unwrap().max_current;
                    println!("{:.2}A", current);
                }
                Commands::GetMode => {
                    match psu.get_active_mode().unwrap() {
                        powersupplies::PsuMode::ConstantVoltage => println!("ConstantVoltage"),
                        powersupplies::PsuMode::ConstantCurrent => println!("ConstantCurrent"),
                    };
                }
                Commands::SetVoltage { voltage } => {
                    psu.set_preset_voltage(*voltage).unwrap();
                }
                Commands::SetCurrent { current } => {
                    psu.set_preset_current(*current).unwrap();
                }
            }
        } else {
            eprintln!("Could not connect to PSU");
        }
    } else {
        eprintln!("There was no subcommand given. Starting GUI.");
        run_ui();
    }
}
