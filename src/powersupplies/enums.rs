#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PsuMode {
    ConstantVoltage,
    ConstantCurrent,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PsuError {
    TransportError,
    InvalidResponse,
    InvalidValue,
}

impl From<std::num::ParseFloatError> for PsuError {
    fn from(_: std::num::ParseFloatError) -> Self {
        Self::InvalidResponse
    }
}

impl From<serialport::Error> for PsuError {
    fn from(_: serialport::Error) -> Self {
        Self::TransportError
    }
}
