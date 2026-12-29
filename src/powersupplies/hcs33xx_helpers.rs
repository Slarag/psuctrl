use crate::powersupplies::base::{PsuLimits, PsuMeasurement, PsuPreset};
use crate::powersupplies::{PsuError, PsuMode};
use serialport;

pub fn find_hcs33xx_serialport(
    available_ports: serialport::Result<Vec<serialport::SerialPortInfo>>,
) -> Option<String> {
    let mut hcs3302_ports: Vec<String> = vec![];
    match available_ports {
        Ok(ports) => {
            for p in ports {
                match p.port_type {
                    serialport::SerialPortType::UsbPort(info) => {
                        if (info.vid == 0x10c4) && (info.pid == 0xea60) {
                            hcs3302_ports.push(p.port_name);
                        }
                    }
                    _ => {}
                }
            }
        }
        Err(e) => {
            eprintln!("{:?}", e);
            eprintln!("Error listing serial ports");
            return None;
        }
    };
    match hcs3302_ports.len() {
        0 => {
            eprintln!("No HCS3302 found");
            None
        }
        1 => Some(String::from(hcs3302_ports[0].clone())),
        _ => {
            eprintln!("More than one HCS3302 found. Please specify the port with --port");
            None
        }
    }
}

pub fn parse_max(response: &str) -> Result<PsuLimits, PsuError> {
    if response.len() != 6 {
        return Err(PsuError::InvalidResponse);
    }
    let max_voltage = response[..3].parse::<f32>()? / 10.0;
    let max_current = response[3..].parse::<f32>()? / 10.0;
    Ok(PsuLimits {
        max_voltage,
        max_current,
        min_current: 0.0,
        min_voltage: 0.0,
    })
}

pub fn parse_preset(response: &str) -> Result<PsuPreset, PsuError> {
    if response.len() != 6 {
        return Err(PsuError::InvalidResponse);
    }
    let voltage = response[..3].parse::<f32>()? / 10.0;
    let current = response[3..].parse::<f32>()? / 10.0;
    Ok(PsuPreset { voltage, current })
}

pub fn parse_actual_values(response: &str) -> Result<PsuMeasurement, PsuError> {
    if response.len() != 9 {
        return Err(PsuError::InvalidResponse);
    }
    let voltage = response[..4].parse::<f32>()? / 100.0;
    let current = response[4..8].parse::<f32>()? / 100.0;
    let mode = match &response[8..9] {
        "0" => PsuMode::ConstantVoltage,
        "1" => PsuMode::ConstantCurrent,
        _ => return Err(PsuError::InvalidResponse),
    };
    Ok(PsuMeasurement {
        voltage,
        current,
        mode,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_find_hcs33xx_serialport() {
        let ports = vec![serialport::SerialPortInfo {
            port_name: String::from("COM1"),
            port_type: serialport::SerialPortType::Unknown,
        }];
        assert_eq!(find_hcs33xx_serialport(Ok(ports)), None);

        let ports = vec![];
        assert_eq!(find_hcs33xx_serialport(Ok(ports)), None);

        let ports = vec![serialport::SerialPortInfo {
            port_name: String::from("COM1"),
            port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid: 0x1234,
                pid: 0x5678,
                serial_number: Some(String::from("1234567890")),
                manufacturer: Some(String::from("Other")),
                product: Some(String::from("Unknown")),
            }),
        }];
        assert_eq!(find_hcs33xx_serialport(Ok(ports)), None);

        let ports = vec![serialport::SerialPortInfo {
            port_name: String::from("COM1"),
            port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                vid: 0x10c4,
                pid: 0xea60,
                serial_number: Some(String::from("1234567890")),
                manufacturer: Some(String::from("Other")),
                product: Some(String::from("Unknown")),
            }),
        }];
        assert_eq!(
            find_hcs33xx_serialport(Ok(ports)),
            Some(String::from("COM1"))
        );

        let ports = vec![
            serialport::SerialPortInfo {
                port_name: String::from("COM1"),
                port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                    vid: 0x10c4,
                    pid: 0xea60,
                    serial_number: Some(String::from("1234567890")),
                    manufacturer: Some(String::from("Other")),
                    product: Some(String::from("Unknown")),
                }),
            },
            serialport::SerialPortInfo {
                port_name: String::from("COM2"),
                port_type: serialport::SerialPortType::UsbPort(serialport::UsbPortInfo {
                    vid: 0x10c4,
                    pid: 0xea60,
                    serial_number: Some(String::from("1234567891")),
                    manufacturer: Some(String::from("Other")),
                    product: Some(String::from("Unknown")),
                }),
            },
        ];
        assert_eq!(find_hcs33xx_serialport(Ok(ports)), None);
    }

    #[test]
    fn test_parse_max_or_preset() {
        assert_eq!(parse_max_or_preset("123156"), Ok((12.3, 15.6)));
        assert_eq!(parse_max_or_preset("999999"), Ok((99.9, 99.9)));
        assert_eq!(parse_max_or_preset("000000"), Ok((0.0, 0.0)));
        assert_eq!(
            parse_max_or_preset("12a156"),
            Err(PsuError::InvalidResponse)
        );
        // assert_eq!(parse_max_or_preset("-23156"), Err(PsuError::InvalidResponse));
        assert_eq!(
            parse_max_or_preset("1231a6"),
            Err(PsuError::InvalidResponse)
        );
        // assert_eq!(parse_max_or_preset("123-56"), Err(PsuError::InvalidResponse));
        // Input too long
        assert_eq!(
            parse_max_or_preset("1234567"),
            Err(PsuError::InvalidResponse)
        );
        // Input too short
        assert_eq!(parse_max_or_preset("12345"), Err(PsuError::InvalidResponse));
    }

    #[test]
    fn test_parse_actual_values() {
        assert_eq!(
            parse_actual_values("123456780"),
            Ok((12.34, 56.78, PsuMode::ConstantVoltage))
        );
        assert_eq!(
            parse_actual_values("123456781"),
            Ok((12.34, 56.78, PsuMode::ConstantCurrent))
        );
        // Invalid mode
        assert_eq!(
            parse_actual_values("123456782"),
            Err(PsuError::InvalidResponse)
        );
        assert_eq!(
            parse_actual_values("12345678a"),
            Err(PsuError::InvalidResponse)
        );
        assert_eq!(
            parse_actual_values("999999990"),
            Ok((99.99, 99.99, PsuMode::ConstantVoltage))
        );
        assert_eq!(
            parse_actual_values("000000000"),
            Ok((0.0, 0.0, PsuMode::ConstantVoltage))
        );
        assert_eq!(
            parse_actual_values("123a56780"),
            Err(PsuError::InvalidResponse)
        );
        assert_eq!(
            parse_actual_values("1234567a0"),
            Err(PsuError::InvalidResponse)
        );
        // Input too long
        assert_eq!(
            parse_actual_values("1234567890"),
            Err(PsuError::InvalidResponse)
        );
        // Input too short
        assert_eq!(
            parse_actual_values("12345678"),
            Err(PsuError::InvalidResponse)
        );
    }
}
