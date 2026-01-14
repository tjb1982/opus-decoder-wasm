//! Opus header parsing for Ogg/Opus streams (RFC 7845).

use crate::error::{OpusError, Result};

/// Opus identification header (OpusHead).
#[derive(Debug, Clone)]
pub struct OpusHead {
    /// Opus version (should be 1)
    pub version: u8,
    /// Number of output channels
    pub channels: u8,
    /// Pre-skip samples (samples to discard at start)
    pub pre_skip: u16,
    /// Original input sample rate (informational only)
    pub input_sample_rate: u32,
    /// Output gain in Q7.8 dB
    pub output_gain: i16,
    /// Channel mapping family
    pub channel_mapping_family: u8,
    /// Number of streams (for mapping family > 0)
    pub stream_count: u8,
    /// Number of coupled streams (for mapping family > 0)
    pub coupled_count: u8,
    /// Channel mapping table (for mapping family > 0)
    pub channel_mapping: Vec<u8>,
}

impl OpusHead {
    /// Parse an OpusHead from packet data.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 19 {
            return Err(OpusError::InvalidOpusHeader(
                "OpusHead too short".into(),
            ));
        }

        // Check magic signature
        if &data[0..8] != b"OpusHead" {
            return Err(OpusError::InvalidOpusHeader(
                "Invalid OpusHead signature".into(),
            ));
        }

        let version = data[8];
        if version > 15 {
            return Err(OpusError::InvalidOpusHeader(format!(
                "Unsupported Opus version: {}",
                version
            )));
        }

        let channels = data[9];
        if channels == 0 {
            return Err(OpusError::InvalidOpusHeader(
                "Channel count cannot be 0".into(),
            ));
        }

        let pre_skip = u16::from_le_bytes([data[10], data[11]]);
        let input_sample_rate = u32::from_le_bytes([data[12], data[13], data[14], data[15]]);
        let output_gain = i16::from_le_bytes([data[16], data[17]]);
        let channel_mapping_family = data[18];

        let (stream_count, coupled_count, channel_mapping) = if channel_mapping_family == 0 {
            // Mapping family 0: mono or stereo, no explicit mapping
            if channels > 2 {
                return Err(OpusError::InvalidOpusHeader(
                    "Mapping family 0 only supports 1-2 channels".into(),
                ));
            }
            let streams = 1u8;
            let coupled = if channels == 2 { 1u8 } else { 0u8 };
            let mapping = if channels == 2 {
                vec![0, 1]
            } else {
                vec![0]
            };
            (streams, coupled, mapping)
        } else {
            // Mapping family 1 or 255: explicit mapping table
            if data.len() < 21 {
                return Err(OpusError::InvalidOpusHeader(
                    "OpusHead too short for channel mapping".into(),
                ));
            }
            let stream_count = data[19];
            let coupled_count = data[20];
            
            if stream_count == 0 {
                return Err(OpusError::InvalidOpusHeader(
                    "Stream count cannot be 0".into(),
                ));
            }
            
            let expected_len = 21 + channels as usize;
            if data.len() < expected_len {
                return Err(OpusError::InvalidOpusHeader(format!(
                    "OpusHead too short for {} channel mapping",
                    channels
                )));
            }
            
            let mapping = data[21..expected_len].to_vec();
            (stream_count, coupled_count, mapping)
        };

        Ok(Self {
            version,
            channels,
            pre_skip,
            input_sample_rate,
            output_gain,
            channel_mapping_family,
            stream_count,
            coupled_count,
            channel_mapping,
        })
    }
}

/// Opus comment header (OpusTags).
#[derive(Debug, Clone)]
pub struct OpusTags {
    /// Vendor string
    pub vendor: String,
    /// User comments
    pub comments: Vec<String>,
}

impl OpusTags {
    /// Parse OpusTags from packet data.
    pub fn parse(data: &[u8]) -> Result<Self> {
        if data.len() < 16 {
            return Err(OpusError::InvalidOpusHeader(
                "OpusTags too short".into(),
            ));
        }

        // Check magic signature
        if &data[0..8] != b"OpusTags" {
            return Err(OpusError::InvalidOpusHeader(
                "Invalid OpusTags signature".into(),
            ));
        }

        let mut pos = 8;

        // Read vendor string
        if pos + 4 > data.len() {
            return Err(OpusError::InvalidOpusHeader("OpusTags truncated".into()));
        }
        let vendor_len = u32::from_le_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ]) as usize;
        pos += 4;

        if pos + vendor_len > data.len() {
            return Err(OpusError::InvalidOpusHeader("OpusTags vendor truncated".into()));
        }
        let vendor = String::from_utf8_lossy(&data[pos..pos + vendor_len]).to_string();
        pos += vendor_len;

        // Read comment count
        if pos + 4 > data.len() {
            return Ok(Self {
                vendor,
                comments: vec![],
            });
        }
        let comment_count = u32::from_le_bytes([
            data[pos],
            data[pos + 1],
            data[pos + 2],
            data[pos + 3],
        ]) as usize;
        pos += 4;

        let mut comments = Vec::with_capacity(comment_count);
        for _ in 0..comment_count {
            if pos + 4 > data.len() {
                break;
            }
            let comment_len = u32::from_le_bytes([
                data[pos],
                data[pos + 1],
                data[pos + 2],
                data[pos + 3],
            ]) as usize;
            pos += 4;

            if pos + comment_len > data.len() {
                break;
            }
            let comment = String::from_utf8_lossy(&data[pos..pos + comment_len]).to_string();
            comments.push(comment);
            pos += comment_len;
        }

        Ok(Self { vendor, comments })
    }
}
