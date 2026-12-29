use clap::Parser;

#[derive(Parser)]
#[command(
    version,
    about,
    long_about = "If run without arguments, the program will start in GUI mode."
)]
pub struct Cli {
    #[arg(
        long,
        short,
        help = "The serial port to use",
        required = false,
        default_value = ""
    )]
    pub port: String,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(clap::Subcommand)]
pub enum Commands {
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
