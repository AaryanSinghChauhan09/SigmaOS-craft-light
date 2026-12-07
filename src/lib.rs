#![forbid(unsafe_code)]
//! Craft RAW/photo lighting, exposure, and color-temperature engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum LightError {
    #[error("exposure EV out of -5.0..=5.0 range")]
    InvalidExposure,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ExposureProfile {
    pub ev: f32,
    pub contrast: f32,
    pub temperature_k: u32,
}

impl ExposureProfile {
    pub fn new(ev: f32, contrast: f32, temperature_k: u32) -> Result<Self, LightError> {
        if !(-5.0..=5.0).contains(&ev) {
            return Err(LightError::InvalidExposure);
        }
        Ok(Self {
            ev,
            contrast: contrast.clamp(0.0, 2.0),
            temperature_k: temperature_k.clamp(2000, 12000),
        })
    }

    pub fn gain_multiplier(&self) -> f32 {
        2.0_f32.powf(self.ev)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exposure_gain_multiplier_aaa() {
        // Arrange & Act
        let p = ExposureProfile::new(1.0, 1.1, 5600).unwrap();

        // Assert
        assert!((p.gain_multiplier() - 2.0).abs() < 1e-6);
    }

    #[test]
    fn test_out_of_range_ev_fails_fast_aaa() {
        // Arrange & Act
        let res = ExposureProfile::new(8.0, 1.0, 5600);

        // Assert
        assert_eq!(res, Err(LightError::InvalidExposure));
    }
}
