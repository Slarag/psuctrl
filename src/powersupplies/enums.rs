#[derive(Debug, PartialEq, Eq)]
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
