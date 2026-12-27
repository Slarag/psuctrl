mod powersupply;

use clap::Parser;
use powersupply::{Hsc3302, PowerSupply};

#[derive(Parser)]
struct Cli {
    #[arg()]
    port: String,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(clap::Subcommand)]
enum Commands {
    SwitchOn,
    SwitchOff,
    IsOn,
    GetPresetVoltage,
    GetPresetCurrent,
    GetActualVoltage,
    GetActualCurrent,
    GetMaximumVoltage,
    GetMaximumCurrent,
    GetMode,
    SetVoltage {
        #[arg()]
        voltage: f32,
    },
    SetCurrent {
        #[arg()]
        current: f32,
    },
}

fn main() {
    let args = Cli::parse();

    println!("port: {:?}", args.port);
    let mut psu = Hsc3302::new(args.port.as_str());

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
                powersupply::PsuMode::ConstantVoltage => println!("ConstantVoltage"),
                powersupply::PsuMode::ConstantCurrent => println!("ConstantCurrent"),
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
    //                 let mut psu = Hsc3302::new(&ports[i].port_name);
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
