use serialport;
use std::io::Read;
use std::time::Duration;

pub enum PsuMode {
    ConstantVoltage,
    ConstantCurrent,
}

#[derive(Debug, PartialEq, Eq)]
pub enum PsuError {
    WriteError,
    InvalidResponse,
    InvalidValue,
}

impl From<std::num::ParseFloatError> for PsuError {
    fn from(_: std::num::ParseFloatError) -> Self {
        Self::InvalidResponse
    }
}

// impl<E> From<E> for PsuError {
//     fn from(value: E) -> Self {
//         Self::InvalidResponse
//     }
// }

pub trait PowerSupply {
    fn switch_on(&mut self) -> Result<(), PsuError>;
    fn switch_off(&mut self) -> Result<(), PsuError>;
    fn is_on(&mut self) -> Result<bool, PsuError>;
    fn set_preset_voltage(&mut self, voltage: f32) -> Result<(), PsuError>;
    fn get_preset_voltage(&mut self) -> Result<f32, PsuError>;
    fn get_actual_voltage(&mut self) -> Result<f32, PsuError>;
    fn get_maximum_voltage(&mut self) -> Result<f32, PsuError>;
    fn set_preset_current(&mut self, voltage: f32) -> Result<(), PsuError>;
    fn get_preset_current(&mut self) -> Result<f32, PsuError>;
    fn get_actual_current(&mut self) -> Result<f32, PsuError>;
    fn get_maximum_current(&mut self) -> Result<f32, PsuError>;
    fn get_current_mode(&mut self) -> Result<PsuMode, PsuError>;
}

pub struct Hsc3302 {
    port: Box<dyn serialport::SerialPort>,
    min_voltage: f32,
    max_voltage: f32,
    min_current: f32,
    max_current: f32,
}

impl Hsc3302 {
    pub fn new(port_name: &str) -> Hsc3302 {
        let port = serialport::new(port_name, 9_600)
            .timeout(Duration::from_millis(1000))
            .open()
            .expect("Failed to open port");
        let mut psu = Hsc3302 {
            port,
            min_voltage: 0.0,
            max_voltage: 0.0,
            min_current: 0.0,
            max_current: 0.0,
        };
        let (max_voltage, max_current) = psu.get_maximum_values().unwrap();
        psu.max_voltage = max_voltage;
        psu.max_current = max_current;
        psu
    }

    fn read_line(&mut self) -> String {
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
                Err(_) => todo!(),
            }
        }
        let response = String::from_utf8(response).unwrap();
        println!("->: {}", &response);
        response
    }

    fn send_command(&mut self, command: &str) -> Result<(), PsuError> {
        self.port.clear(serialport::ClearBuffer::Input).unwrap();
        println!("CMD: {}", &command);
        match self.port.write(format!("{}\r", command).as_bytes()) {
            Ok(_) => Ok(()),
            Err(_) => Err(PsuError::WriteError),
        }
    }

    fn run_command(&mut self, command: &str) -> Result<String, PsuError> {
        self.send_command(command)?;
        let value = self.read_line();
        let ack = self.read_line();
        match ack.as_str() {
            "OK" => Ok(value),
            _ => Err(PsuError::InvalidResponse),
        }
    }

    fn run_write_command(&mut self, command: &str) -> Result<(), PsuError> {
        self.send_command(command)?;
        let ack = self.read_line();
        match ack.as_str() {
            "OK" => Ok(()),
            _ => Err(PsuError::InvalidResponse),
        }
    }

    fn get_maximum_values(&mut self) -> Result<(f32, f32), PsuError> {
        let response = self.run_command("GMAX")?;
        let preset_voltage = response[..3].parse::<f32>()? / 10.0;
        let preset_current = response[3..].parse::<f32>()? / 10.0;
        Ok((preset_voltage, preset_current))
    }

    fn get_preset_values(&mut self) -> Result<(f32, f32), PsuError> {
        let response = self.run_command("GETS")?;
        let preset_voltage = response[..3].parse::<f32>()? / 10.0;
        let preset_current = response[3..].parse::<f32>()? / 10.0;
        Ok((preset_voltage, preset_current))
    }

    fn get_actual_values(&mut self) -> Result<(f32, f32, PsuMode), PsuError> {
        let response = self.run_command("GETD")?;
        let actual_voltage = response[..4].parse::<f32>()? / 100.0;
        let actual_current = response[4..8].parse::<f32>()? / 100.0;
        let mode = match &response[8..9] {
            "0" => PsuMode::ConstantVoltage,
            "1" => PsuMode::ConstantCurrent,
            _ => return Err(PsuError::InvalidResponse),
        };
        Ok((actual_voltage, actual_current, mode))
    }
}

impl PowerSupply for Hsc3302 {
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
        if self.min_voltage > voltage || voltage > self.max_voltage {
            return Err(PsuError::InvalidValue);
        }
        let cmd = format!("VOLT{:03.0}", voltage * 10.0);
        self.run_write_command(&cmd)
    }

    fn get_preset_voltage(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_preset_values()?.0)
    }

    fn get_actual_voltage(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_actual_values()?.0)
    }

    fn get_maximum_voltage(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_maximum_values()?.0)
    }

    fn set_preset_current(&mut self, current: f32) -> Result<(), PsuError> {
        if self.min_current > current || current > self.max_current {
            return Err(PsuError::InvalidValue);
        }
        let cmd = format!("CURR{:03.0}", current * 10.0);
        self.run_write_command(&cmd)
    }

    fn get_preset_current(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_preset_values()?.1)
    }

    fn get_actual_current(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_actual_values()?.1)
    }

    fn get_maximum_current(&mut self) -> Result<f32, PsuError> {
        Ok(self.get_maximum_values()?.1)
    }

    fn get_current_mode(&mut self) -> Result<PsuMode, PsuError> {
        Ok(self.get_actual_values()?.2)
    }
}
