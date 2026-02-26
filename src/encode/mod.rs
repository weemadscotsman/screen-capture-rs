//! Video encoding module

use std::time::Instant;

pub mod software;

/// Types of encoders available
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EncoderType {
    HardwareNvidia,
    HardwareAMD,
    HardwareIntel,
    Software,
}

/// Encoded video frame
pub struct EncodedFrame {
    pub data: Vec<u8>,
    pub timestamp: Instant,
    pub is_keyframe: bool,
    pub width: u32,
    pub height: u32,
}

/// Hardware encoder trait
pub trait HardwareEncoder: Send + Sync {
    fn encode(&mut self, frame: &[u8], width: u32, height: u32) -> Result<EncodedFrame, EncoderError>;
    fn encoder_type(&self) -> EncoderType;
    fn flush(&mut self) -> Result<Vec<EncodedFrame>, EncoderError>;
}

/// Encoder errors
#[derive(Debug)]
pub enum EncoderError {
    InitializationFailed(String),
    EncodeFailed(String),
    HardwareNotAvailable,
    InvalidInput,
}

impl std::fmt::Display for EncoderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EncoderError::InitializationFailed(msg) => write!(f, "Initialization failed: {}", msg),
            EncoderError::EncodeFailed(msg) => write!(f, "Encode failed: {}", msg),
            EncoderError::HardwareNotAvailable => write!(f, "Hardware encoder not available"),
            EncoderError::InvalidInput => write!(f, "Invalid input"),
        }
    }
}

impl std::error::Error for EncoderError {}

/// GPU vendor identification
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GpuVendor {
    Nvidia,
    AMD,
    Intel,
    Unknown,
}

impl GpuVendor {
    pub fn from_vendor_id(vendor_id: u32) -> Self {
        match vendor_id {
            0x10DE => GpuVendor::Nvidia,
            0x1002 => GpuVendor::AMD,
            0x8086 => GpuVendor::Intel,
            _ => GpuVendor::Unknown,
        }
    }
    
    pub fn as_str(&self) -> &'static str {
        match self {
            GpuVendor::Nvidia => "NVIDIA",
            GpuVendor::AMD => "AMD",
            GpuVendor::Intel => "Intel",
            GpuVendor::Unknown => "Unknown",
        }
    }
}

/// Detect available GPUs
pub fn detect_available_gpus() -> Vec<GpuVendor> {
    // Simulate GPU detection
    vec![GpuVendor::Nvidia]
}

/// Check if specific GPU is available
pub fn is_gpu_available(vendor: GpuVendor) -> bool {
    detect_available_gpus().contains(&vendor)
}

/// Create best available encoder
pub fn create_encoder(_preferred: Option<EncoderType>) -> Box<dyn HardwareEncoder> {
    // For demo, always return software encoder
    Box::new(software::SoftwareEncoder::new())
}
