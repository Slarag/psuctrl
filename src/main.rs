mod powersupplies;

use crate::powersupplies::find_hcs33xx_serialport;
use clap::Parser;
use powersupplies::{Hcs33xx, PowerSupply};
use std::process::exit;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[arg(
        long,
        short,
        help = "The serial port to use",
        required = false,
        default_value = ""
    )]
    port: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand)]
enum Commands {
    #[command(about = "Switch the power supply on")]
    SwitchOn,
    #[command(about = "Switch the power supply off")]
    SwitchOff,
    #[command(about = "Check if the power supply is on")]
    IsOn,
    #[command(about = "Get the preset voltage")]
    GetPresetVoltage,
    #[command(about = "Get the preset current")]
    GetPresetCurrent,
    #[command(about = "Get the actual voltage")]
    GetActualVoltage,
    #[command(about = "Get the actual current")]
    GetActualCurrent,
    #[command(about = "Get the maximum voltage")]
    GetMaximumVoltage,
    #[command(about = "Get the maximum current")]
    GetMaximumCurrent,
    #[command(about = "Get the currently active mode (CC/CV)")]
    GetMode,
    #[command(about = "Set the preset voltage")]
    SetVoltage {
        #[arg(help = "The voltage to be set")]
        voltage: f32,
    },
    #[command(about = "Set the preset current")]
    SetCurrent {
        #[arg(help = "The current to be set")]
        current: f32,
    },
}

fn create_psu(args: &Cli) -> Hcs33xx {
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

fn main() {
    let args = Cli::parse();

    let mut psu = create_psu(&args);

    match &args.command {
        Some(Commands::SwitchOn) => {
            psu.switch_on().unwrap();
        }
        Some(Commands::SwitchOff) => {
            psu.switch_off().unwrap();
        }
        Some(Commands::IsOn) => {
            match psu.is_on().unwrap() {
                true => println!("ON"),
                false => println!("OFF"),
            };
        }
        Some(Commands::GetPresetVoltage) => {
            let voltage = psu.get_preset_voltage().unwrap();
            println!("{:.2}V", voltage);
        }
        Some(Commands::GetPresetCurrent) => {
            let voltage = psu.get_preset_current().unwrap();
            println!("{:.2}A", voltage);
        }
        Some(Commands::GetActualVoltage) => {
            let voltage = psu.get_actual_voltage().unwrap();
            println!("{:.2}V", voltage);
        }
        Some(Commands::GetActualCurrent) => {
            let voltage = psu.get_actual_current().unwrap();
            println!("{:.2}A", voltage);
        }
        Some(Commands::GetMaximumVoltage) => {
            let voltage = psu.get_maximum_voltage().unwrap();
            println!("{:.2}V", voltage);
        }
        Some(Commands::GetMaximumCurrent) => {
            let voltage = psu.get_maximum_current().unwrap();
            println!("{:.2}A", voltage);
        }
        Some(Commands::GetMode) => {
            match psu.get_current_mode().unwrap() {
                powersupplies::PsuMode::ConstantVoltage => println!("ConstantVoltage"),
                powersupplies::PsuMode::ConstantCurrent => println!("ConstantCurrent"),
            };
        }
        Some(Commands::SetVoltage { voltage }) => {
            psu.set_preset_voltage(*voltage).unwrap();
        }
        Some(Commands::SetCurrent { current }) => {
            psu.set_preset_current(*current).unwrap();
        }
        None => {
            println!("There was no subcommand given");
        }
    }

    // let ports = serialport::available_ports().expect("No ports found!");
    // println!("Available ports ({}):", ports.len());
    // for (index, p) in ports.iter().enumerate() {
    //     println!("\t{}) {}", index, p.port_name);
    // }
    // loop {
    //     let mut input = String::new();
    //
    //     std::io::stdin()
    //         .read_line(&mut input)
    //         .expect("Failed to read line");
    //
    //     match input.trim().parse::<usize>() {
    //         Ok(i) if (i < ports.len()) => {
    //             println!("You entered: {}", i);
    //             if i == 0 {
    //                 let mut psu = Hcs3302::new(&ports[i].port_name);
    //                 psu.switch_on().unwrap();
    //                 psu.set_preset_voltage(12.0).unwrap();
    //                 // sleep(Duration::from_secs(1));
    //                 println!("Voltage:\t{:?}V", psu.get_actual_voltage().unwrap());
    //                 println!("Current:\t{:?}A", psu.get_actual_current().unwrap());
    //                 // psu.switch_off();
    //                 break;
    //             }
    //         }
    //         // Ok(_) => {
    //         //     println!("Invalid input: {}", e);
    //         // },
    //         // Err(e) => {
    //         //     println!("Invalid input: {}", e);
    //         // },
    //         _ => {
    //             println!("Invalid input");
    //         },
    //     }
    // }
}
