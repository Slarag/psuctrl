use crate::powersupplies::{PsuError, PsuMode};
// use std::io::{Read, Write};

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
