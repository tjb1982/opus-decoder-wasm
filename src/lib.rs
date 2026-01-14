//! RFC 7845-compliant Ogg/Opus decoder for WebAssembly.
//!
//! This module provides WASM bindings for decoding Ogg/Opus audio files
//! with proper handling of:
//! - Pre-skip trimming (samples to discard at start)
//! - Granule-based end trimming (samples to discard at end)
//! - Multichannel audio (up to 255 channels via opus_multistream_decoder)

mod decoder;
mod error;
mod opus_header;

use decoder::OpusDecoder;
use error::{OpusError, Result};
use opus_header::OpusHead;
use ogg::reading::PacketReader;
use std::io::Cursor;
use wasm_bindgen::prelude::*;

/// Maximum samples per channel for decoding buffer
const MAX_SAMPLES_PER_CHANNEL: usize = 5760; // 120ms at 48kHz

/// Initialize panic hook for better error messages in WASM.
#[wasm_bindgen(start)]
pub fn init() {
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

/// Result of decoding an Ogg/Opus file.
#[wasm_bindgen]
pub struct DecodeResult {
    /// Interleaved samples for all channels
    samples: Vec<f32>,
    /// Number of channels
    channels: u8,
    /// Number of samples per channel
    samples_per_channel: usize,
}

#[wasm_bindgen]
impl DecodeResult {
    /// Get the number of channels.
    #[wasm_bindgen(getter)]
    pub fn channels(&self) -> u8 {
        self.channels
    }

    /// Get the sample rate (always 48000 for Opus).
    #[wasm_bindgen(getter, js_name = "sampleRate")]
    pub fn sample_rate(&self) -> u32 {
        48000
    }

    /// Get the number of samples per channel.
    #[wasm_bindgen(getter, js_name = "samplesPerChannel")]
    pub fn samples_per_channel(&self) -> usize {
        self.samples_per_channel
    }

    /// Get channel data as a Float32Array.
    #[wasm_bindgen(js_name = "getChannelData")]
    pub fn get_channel_data(&self, channel: u8) -> Vec<f32> {
        if channel >= self.channels {
            return vec![];
        }

        let ch = channel as usize;
        let channels = self.channels as usize;
        
        self.samples
            .iter()
            .skip(ch)
            .step_by(channels)
            .copied()
            .collect()
    }
}

/// Information about an Ogg/Opus file.
#[wasm_bindgen]
pub struct OggOpusInfo {
    channels: u8,
    pre_skip: u16,
    input_sample_rate: u32,
    output_gain: i16,
    channel_mapping_family: u8,
    packet_count: usize,
    final_granule_position: u64,
}

#[wasm_bindgen]
impl OggOpusInfo {
    #[wasm_bindgen(getter)]
    pub fn channels(&self) -> u8 {
        self.channels
    }

    #[wasm_bindgen(getter, js_name = "preSkip")]
    pub fn pre_skip(&self) -> u16 {
        self.pre_skip
    }

    #[wasm_bindgen(getter, js_name = "inputSampleRate")]
    pub fn input_sample_rate(&self) -> u32 {
        self.input_sample_rate
    }

    #[wasm_bindgen(getter, js_name = "outputGain")]
    pub fn output_gain(&self) -> i16 {
        self.output_gain
    }

    #[wasm_bindgen(getter, js_name = "channelMappingFamily")]
    pub fn channel_mapping_family(&self) -> u8 {
        self.channel_mapping_family
    }

    #[wasm_bindgen(getter, js_name = "packetCount")]
    pub fn packet_count(&self) -> usize {
        self.packet_count
    }

    #[wasm_bindgen(getter, js_name = "finalGranulePosition")]
    pub fn final_granule_position(&self) -> u64 {
        self.final_granule_position
    }

    #[wasm_bindgen(getter, js_name = "expectedOutputSamples")]
    pub fn expected_output_samples(&self) -> u64 {
        self.final_granule_position.saturating_sub(self.pre_skip as u64)
    }
}

/// Decode a complete Ogg/Opus file.
///
/// This function properly handles RFC 7845 compliance:
/// - Reads OpusHead for pre-skip and channel mapping
/// - Discards pre-skip samples at the beginning
/// - Discards samples after final granule position (end trimming)
///
/// # Arguments
/// * `data` - Complete Ogg/Opus file as a byte array
///
/// # Returns
/// DecodeResult with channel data, or throws on error.
#[wasm_bindgen(js_name = "decodeOggOpus")]
pub fn decode_ogg_opus(data: &[u8]) -> std::result::Result<DecodeResult, JsValue> {
    decode_internal(data).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Get information about an Ogg/Opus file without fully decoding.
#[wasm_bindgen(js_name = "getOggOpusInfo")]
pub fn get_ogg_opus_info(data: &[u8]) -> std::result::Result<OggOpusInfo, JsValue> {
    get_info_internal(data).map_err(|e| JsValue::from_str(&e.to_string()))
}

fn get_info_internal(data: &[u8]) -> Result<OggOpusInfo> {
    let cursor = Cursor::new(data);
    let mut reader = PacketReader::new(cursor);

    // Read first packet (OpusHead)
    let head_packet = reader
        .read_packet()?
        .ok_or_else(|| OpusError::InvalidOggStream("Empty Ogg stream".into()))?;

    let head = OpusHead::parse(&head_packet.data)?;

    // Skip OpusTags (second packet)
    let _ = reader.read_packet()?;

    // Count packets and find final granule position
    let mut packet_count = 0usize;
    let mut final_granule = 0u64;

    while let Some(packet) = reader.read_packet()? {
        packet_count += 1;
        if packet.last_in_stream() {
            final_granule = packet.absgp_page();
        } else if packet.absgp_page() > 0 {
            final_granule = packet.absgp_page();
        }
    }

    Ok(OggOpusInfo {
        channels: head.channels,
        pre_skip: head.pre_skip,
        input_sample_rate: head.input_sample_rate,
        output_gain: head.output_gain,
        channel_mapping_family: head.channel_mapping_family,
        packet_count,
        final_granule_position: final_granule,
    })
}

fn decode_internal(data: &[u8]) -> Result<DecodeResult> {
    let cursor = Cursor::new(data);
    let mut reader = PacketReader::new(cursor);

    // Read first packet (OpusHead)
    let head_packet = reader
        .read_packet()?
        .ok_or_else(|| OpusError::InvalidOggStream("Empty Ogg stream".into()))?;

    let head = OpusHead::parse(&head_packet.data)?;
    let channels = head.channels;
    let pre_skip = head.pre_skip as usize;
    let output_gain = head.output_gain;

    // Create decoder with proper channel mapping
    let mut decoder = if head.channel_mapping_family == 0 {
        OpusDecoder::new_simple(channels)?
    } else {
        OpusDecoder::new(
            channels,
            head.stream_count,
            head.coupled_count,
            &head.channel_mapping,
        )?
    };

    // Skip second packet (OpusTags)
    let _ = reader.read_packet()?;

    // Decode all audio packets
    let mut all_samples: Vec<f32> = Vec::new();
    let mut decode_buffer = vec![0f32; MAX_SAMPLES_PER_CHANNEL * channels as usize];
    let mut final_granule_position = 0u64;

    while let Some(packet) = reader.read_packet()? {
        // Track the final granule position
        let page_granule = packet.absgp_page();
        if page_granule > 0 {
            final_granule_position = page_granule;
        }

        // Decode the packet
        let samples_decoded = decoder.decode(&packet.data, &mut decode_buffer)?;
        
        // Append interleaved samples
        let total_samples = samples_decoded * channels as usize;
        all_samples.extend_from_slice(&decode_buffer[..total_samples]);
    }

    // Calculate total samples per channel decoded
    let total_samples_per_channel = all_samples.len() / channels as usize;

    // Apply pre-skip (discard samples at the beginning)
    let samples_after_preskip = if pre_skip >= total_samples_per_channel {
        vec![]
    } else {
        // Skip pre_skip samples from each channel (interleaved)
        let skip_samples = pre_skip * channels as usize;
        all_samples[skip_samples..].to_vec()
    };

    let samples_per_channel_after_preskip = samples_after_preskip.len() / channels as usize;

    // Apply end trimming based on final granule position (RFC 7845)
    // final_granule_position tells us the exact sample count we should output
    let expected_samples = if final_granule_position > 0 {
        (final_granule_position as usize).saturating_sub(pre_skip)
    } else {
        samples_per_channel_after_preskip
    };

    let mut final_samples = if expected_samples < samples_per_channel_after_preskip {
        // Trim excess samples at the end
        let keep_samples = expected_samples * channels as usize;
        samples_after_preskip[..keep_samples].to_vec()
    } else {
        samples_after_preskip
    };

    // Apply output gain (RFC 7845 Section 5.1)
    // Gain is in Q7.8 format: units of 1/256 dB
    // Linear gain = 10^(output_gain / (256 * 20))
    if output_gain != 0 {
        let gain_db = output_gain as f32 / 256.0;
        let linear_gain = 10.0_f32.powf(gain_db / 20.0);
        for sample in &mut final_samples {
            *sample *= linear_gain;
        }
    }

    let final_samples_per_channel = final_samples.len() / channels as usize;

    Ok(DecodeResult {
        samples: final_samples,
        channels,
        samples_per_channel: final_samples_per_channel,
    })
}
