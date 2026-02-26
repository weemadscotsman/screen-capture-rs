//! Software encoder using RLE compression

use super::{EncoderError, EncoderType, HardwareEncoder, EncodedFrame};
use std::time::Instant;

/// Software encoder with RLE compression
pub struct SoftwareEncoder {
    frame_count: u64,
}

impl SoftwareEncoder {
    pub fn new() -> Self {
        Self { frame_count: 0 }
    }
    
    /// Compress frame using RLE
    fn compress(&self, data: &[u8]) -> Vec<u8> {
        if data.is_empty() {
            return vec![];
        }
        
        let mut compressed = Vec::with_capacity(data.len() / 2);
        compressed.extend_from_slice(&(data.len() as u64).to_le_bytes());
        
        let mut i = 0;
        while i < data.len() {
            let current = data[i];
            let mut count: u8 = 1;
            
            while (i + count as usize) < data.len()
                && count < 255
                && data[i + count as usize] == current
            {
                count = count.saturating_add(1);
            }
            
            compressed.push(count);
            compressed.push(current);
            i = i.saturating_add(count as usize);
        }
        
        compressed
    }
}

impl HardwareEncoder for SoftwareEncoder {
    fn encode(&mut self, frame: &[u8], width: u32, height: u32) -> Result<EncodedFrame, EncoderError> {
        // Validate input
        if frame.is_empty() || width == 0 || height == 0 {
            return Err(EncoderError::InvalidInput);
        }
        
        // Check buffer size
        let expected = (width as usize).saturating_mul(height as usize).saturating_mul(4);
        if frame.len() < expected {
            return Err(EncoderError::InvalidInput);
        }
        
        let compressed = self.compress(frame);
        self.frame_count += 1;
        
        Ok(EncodedFrame {
            data: compressed,
            timestamp: Instant::now(),
            is_keyframe: true,
            width,
            height,
        })
    }
    
    fn encoder_type(&self) -> EncoderType {
        EncoderType::Software
    }
    
    fn flush(&mut self) -> Result<Vec<EncodedFrame>, EncoderError> {
        Ok(vec![])
    }
}

impl Default for SoftwareEncoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_basic_encode() {
        let mut enc = SoftwareEncoder::new();
        let frame = vec![0u8; 100 * 100 * 4];
        let result = enc.encode(&frame, 100, 100);
        assert!(result.is_ok());
        
        let encoded = result.unwrap();
        assert_eq!(encoded.width, 100);
        assert_eq!(encoded.height, 100);
        assert!(encoded.is_keyframe);
    }
    
    #[test]
    fn test_invalid_input() {
        let mut enc = SoftwareEncoder::new();
        assert!(enc.encode(&[], 0, 0).is_err());
        assert!(enc.encode(&[1,2,3], 0, 100).is_err());
    }
}
