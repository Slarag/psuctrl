use serialport;
use std::io::Read;
use std::time::Duration;

use crate::powersupplies::base::{PsuMeasurement, PowerSupply, PsuPreset, PsuLimits};
use crate::powersupplies::hcs33xx_helpers::{parse_actual_values, parse_max, parse_preset};
use crate::powersupplies::{PsuError, PsuMode};
use crate::powersupplies::PsuError::TransportError;
// use std::io::{Read, Write};

pub struct Hcs33xx {
    port: Box<dyn serialport::SerialPort>,
    limits: Option<PsuLimits>,
}

impl Hcs33xx {
    pub fn new(port_name: &str) -> Result<Hcs33xx, PsuError> {
        let port = serialport::new(port_name, 9_600)
            .timeout(Duration::from_millis(1000))
            .open()?;
            // .expect("Failed to open port");
        let mut psu = Hcs33xx {
            port,
            limits: None,
        };
        psu.limits = Some(psu.get_limits()?);
        Ok(psu)
    }

    fn read_line(&mut self) -> Result<String, PsuError> {
        let mut response = Vec::new();
        let mut serial_buf = [0u8; 1];
        loop {
            match self.port.read(&mut serial_buf) {
                Ok(1) => {
                    if serial_buf[0] == b'\r' {
                        break;
                    }

                    response.push(serial_buf[0]);
                }
                Ok(_) => {}
                Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
                    println!("Timeout");
                    break;
                }
                // Err(e) => return Err(e.into()),
                Err(_) => return Err(TransportError)
            }
        }
        let response = String::from_utf8(response).unwrap();
        println!("->: {}", &response);
        Ok(response)
    }

    fn send_command(&mut self, command: &str) -> Result<(), PsuError> {
        self.port.clear(serialport::ClearBuffer::Input)?;
        println!("CMD: {}", &command);
        match self.port.write(format!("{}\r", command).as_bytes()) {
            Ok(_) => Ok(()),
            Err(_) => Err(PsuError::TransportError),
        }
    }

    fn run_command(&mut self, command: &str) -> Result<String, PsuError> {
        self.send_command(command)?;
        let value = self.read_line()?;
        let ack = self.read_line()?;
        match ack.as_str() {
            "OK" => Ok(value),
            _ => Err(PsuError::InvalidResponse),
        }
    }

    fn run_write_command(&mut self, command: &str) -> Result<(), PsuError> {
        self.send_command(command)?;
        let ack = self.read_line()?;
        match ack.as_str() {
            "OK" => Ok(()),
            _ => Err(PsuError::InvalidResponse),
        }
    }
}

impl PowerSupply for Hcs33xx {
    fn switch_on(&mut self) -> Result<(), PsuError> {
        self.run_write_command("SOUT0")
    }

    fn switch_off(&mut self) -> Result<(), PsuError> {
        self.run_write_command("SOUT1")
    }

    fn is_on(&mut self) -> Result<bool, PsuError> {
        let response = self.run_command("GOUT")?;
        Ok(response == "0")
    }

    fn set_preset_voltage(&mut self, voltage: f32) -> Result<(), PsuError> {
        if let Some(limits) = self.limits.as_mut() {
            if limits.min_voltage > voltage || voltage > limits.max_voltage {
                return Err(PsuError::InvalidValue);
            }
        }
        let cmd = format!("VOLT{:03.0}", voltage * 10.0);
        self.run_write_command(&cmd)
    }

    fn get_preset_voltage(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_preset()?.voltage)
    }

    fn get_actual_voltage(&mut self) -> Result<f32, PsuError> {
        Ok(self.measure()?.voltage)
    }

    fn set_preset_current(&mut self, current: f32) -> Result<(), PsuError> {
        if let Some(limits) = self.limits.as_mut() {
            if limits.min_current > current || current > limits.max_current {
                return Err(PsuError::InvalidValue);
            }
        }
        let cmd = format!("CURR{:03.0}", current * 10.0);
        self.run_write_command(&cmd)
    }

    fn get_preset_current(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_preset()?.current)
    }

    fn get_actual_current(&mut self) -> Result<f32, PsuError> {
        Ok(self.measure()?.current)
    }

    fn get_active_mode(&mut self) -> Result<PsuMode, PsuError> {
        Ok(self.measure()?.mode)
    }

    fn get_preset(&mut self) -> Result<PsuPreset, PsuError> {
        let response = self.run_command("GETS")?;
        parse_preset(&response)
    }

    fn measure(&mut self) -> Result<PsuMeasurement, PsuError> {
        let response = self.run_command("GETD")?;
        parse_actual_values(&response)
    }

    fn get_limits(&mut self) -> Result<PsuLimits, PsuError> {
        if let Some(limits) = self.limits.as_mut() {
            Ok(limits.clone())
        } else {
            let response = self.run_command("GMAX")?;
            parse_max(&response)
        }
    }
}
