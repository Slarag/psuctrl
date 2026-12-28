use crate::powersupplies::{PsuError, PsuMode};
// use std::io::{Read, Write};

#[derive(Debug, Clone, Copy)]
pub struct PsuLimits {
    pub min_voltage: f32,
    pub max_voltage: f32,
    pub min_current: f32,
    pub max_current: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct PsuMeasurement {
    pub voltage: f32,
    pub current: f32,
    pub mode: PsuMode,
}

#[derive(Debug, Clone, Copy)]
pub struct PsuPreset {
    pub voltage: f32,
    pub current: f32,
}

pub trait PowerSupply {
    fn switch_on(&mut self) -> Result<(), PsuError>;
    fn switch_off(&mut self) -> Result<(), PsuError>;
    fn is_on(&mut self) -> Result<bool, PsuError>;
    fn set_preset_voltage(&mut self, voltage: f32) -> Result<(), PsuError>;
    fn get_preset_voltage(&mut self) -> Result<f32, PsuError>;
    fn get_actual_voltage(&mut self) -> Result<f32, PsuError>;
    fn set_preset_current(&mut self, voltage: f32) -> Result<(), PsuError>;
    fn get_preset_current(&mut self) -> Result<f32, PsuError>;
    fn get_actual_current(&mut self) -> Result<f32, PsuError>;
    fn get_active_mode(&mut self) -> Result<PsuMode, PsuError>;
    fn get_preset(&mut self) -> Result<PsuPreset, PsuError>;
    fn measure(&mut self) -> Result<PsuMeasurement, PsuError>;
    fn get_limits(&mut self) -> Result<PsuLimits, PsuError>;
}
