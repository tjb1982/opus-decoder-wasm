//! Opus decoder implementation using unopus (pure Rust libopus).

use crate::error::{OpusError, Result};
use unopus::*;

/// Maximum frame size for 48kHz audio (120ms)
const MAX_FRAME_SIZE: usize = 5760;

/// Opus decoder wrapper using the multistream API for multichannel support.
pub struct OpusDecoder {
    decoder: *mut OpusMSDecoder,
    channels: u8,
    streams: u8,
    coupled_streams: u8,
}

impl OpusDecoder {
    /// Create a new multistream Opus decoder.
    ///
    /// # Arguments
    /// * `channels` - Number of output channels (1-255)
    /// * `streams` - Number of Opus streams
    /// * `coupled_streams` - Number of coupled (stereo) streams
    /// * `mapping` - Channel mapping table
    pub fn new(
        channels: u8,
        streams: u8,
        coupled_streams: u8,
        mapping: &[u8],
    ) -> Result<Self> {
        if channels == 0 {
            return Err(OpusError::InvalidOpusHeader("channels must be > 0".into()));
        }

        let mut error: i32 = 0;
        
        let decoder = unsafe {
            opus_multistream_decoder_create(
                48000, // Opus always decodes at 48kHz
                channels as i32,
                streams as i32,
                coupled_streams as i32,
                mapping.as_ptr(),
                &mut error,
            )
        };

        if error != 0 || decoder.is_null() {
            return Err(OpusError::DecoderError(error));
        }

        Ok(Self {
            decoder,
            channels,
            streams,
            coupled_streams,
        })
    }

    /// Create a simple decoder for mono or stereo (channel mapping family 0).
    pub fn new_simple(channels: u8) -> Result<Self> {
        if channels == 0 || channels > 2 {
            return Err(OpusError::InvalidOpusHeader(
                "Simple decoder only supports 1-2 channels".into(),
            ));
        }

        let streams = 1u8;
        let coupled_streams = if channels == 2 { 1u8 } else { 0u8 };
        let mapping: [u8; 2] = [0, 1];

        Self::new(channels, streams, coupled_streams, &mapping[..channels as usize])
    }

    /// Decode an Opus packet into float samples.
    ///
    /// Returns the number of samples per channel decoded.
    pub fn decode(&mut self, packet: &[u8], output: &mut [f32]) -> Result<usize> {
        let max_samples = output.len() / self.channels as usize;
        
        if max_samples < MAX_FRAME_SIZE {
            return Err(OpusError::DecoderError(-1)); // Buffer too small
        }

        let samples = unsafe {
            opus_multistream_decode_float(
                self.decoder,
                packet.as_ptr(),
                packet.len() as i32,
                output.as_mut_ptr(),
                max_samples as i32,
                0, // No FEC
            )
        };

        if samples < 0 {
            return Err(OpusError::DecoderError(samples));
        }

        Ok(samples as usize)
    }

    /// Get the number of channels.
    pub fn channels(&self) -> u8 {
        self.channels
    }

    /// Get the number of streams.
    pub fn streams(&self) -> u8 {
        self.streams
    }

    /// Get the number of coupled streams.
    pub fn coupled_streams(&self) -> u8 {
        self.coupled_streams
    }
}

impl Drop for OpusDecoder {
    fn drop(&mut self) {
        if !self.decoder.is_null() {
            unsafe {
                opus_multistream_decoder_destroy(self.decoder);
            }
        }
    }
}

// Safety: The decoder handle is thread-safe for single-threaded WASM use
unsafe impl Send for OpusDecoder {}
