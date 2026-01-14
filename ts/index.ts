/**
 * @pojagi/opus-decoder-wasm
 * 
 * RFC 7845-compliant Ogg/Opus decoder with multichannel support.
 * 
 * This module provides a high-level TypeScript wrapper around the WASM decoder,
 * with a similar API to ogg-opus-decoder for easy migration.
 */

// Re-export WASM bindings
export { decodeOggOpus, getOggOpusInfo, DecodeResult } from '../pkg/opus_decoder_wasm.js';

import init, { decodeOggOpus as wasmDecode, DecodeResult } from '../pkg/opus_decoder_wasm.js';

let initialized = false;
let initPromise: Promise<void> | null = null;

/**
 * Initialize the WASM module. Must be called before decoding.
 * Safe to call multiple times - will only initialize once.
 */
export async function initialize(): Promise<void> {
    if (initialized) return;
    
    if (!initPromise) {
        initPromise = init().then(() => {
            initialized = true;
        });
    }
    
    await initPromise;
}

/**
 * Decoded audio result with channel data
 */
export interface DecodedAudio {
    /** Channel data as Float32Arrays */
    channelData: Float32Array[];
    /** Sample rate (always 48000 for Opus) */
    sampleRate: number;
    /** Number of channels */
    numberOfChannels: number;
    /** Number of samples per channel */
    length: number;
}

/**
 * Ogg/Opus file information
 */
export interface OggOpusInfo {
    /** Number of audio channels */
    channels: number;
    /** Pre-skip samples */
    preSkip: number;
    /** Original input sample rate (informational) */
    inputSampleRate: number;
    /** Output gain in dB */
    outputGain: number;
    /** Channel mapping family (0, 1, or 255) */
    channelMappingFamily: number;
    /** Number of Opus packets */
    packetCount: number;
    /** Final granule position (u64) */
    finalGranulePosition: bigint;
    /** Expected output samples (finalGranule - preSkip) */
    expectedOutputSamples: bigint;
}

/**
 * Decode a complete Ogg/Opus file.
 * 
 * This decoder properly handles:
 * - Pre-skip trimming (samples discarded at start)
 * - Granule-based end trimming (samples discarded at end)
 * - Multichannel audio (up to 255 channels)
 * 
 * @param data - Complete Ogg/Opus file as ArrayBuffer or Uint8Array
 * @returns Decoded audio with channel data
 */
export async function decode(data: ArrayBuffer | Uint8Array): Promise<DecodedAudio> {
    await initialize();
    
    const uint8Data = data instanceof Uint8Array ? data : new Uint8Array(data);
    const result: DecodeResult = wasmDecode(uint8Data);
    
    // Extract channel data
    const channelData: Float32Array[] = [];
    const channels = result.channels;
    
    for (let ch = 0; ch < channels; ch++) {
        channelData.push(result.getChannelData(ch));
    }
    
    return {
        channelData,
        sampleRate: result.sampleRate,
        numberOfChannels: channels,
        length: result.samplesPerChannel,
    };
}

/**
 * Get information about an Ogg/Opus file without fully decoding it.
 * 
 * @param data - Complete Ogg/Opus file as ArrayBuffer or Uint8Array
 * @returns File information including channel count, pre-skip, granule position
 */
export async function getInfo(data: ArrayBuffer | Uint8Array): Promise<OggOpusInfo> {
    await initialize();
    
    const uint8Data = data instanceof Uint8Array ? data : new Uint8Array(data);
    
    // Import and call the WASM function
    const { getOggOpusInfo } = await import('../pkg/opus_decoder_wasm.js');
    return getOggOpusInfo(uint8Data) as OggOpusInfo;
}

/**
 * High-level decoder class for API compatibility with ogg-opus-decoder.
 * 
 * Unlike ogg-opus-decoder, this is a simple wrapper since our WASM module
 * handles complete files directly. Each decode() call is independent.
 */
export class OggOpusDecoder {
    private _ready: Promise<void>;
    
    constructor() {
        this._ready = initialize();
    }
    
    /** Promise that resolves when the decoder is ready */
    get ready(): Promise<void> {
        return this._ready;
    }
    
    /**
     * Decode a complete Ogg/Opus file.
     * 
     * @param data - Complete Ogg/Opus file data
     * @returns Decoded audio result
     */
    async decodeFile(data: Uint8Array): Promise<{
        channelData: Float32Array[];
        samplesDecoded: number;
        sampleRate: number;
        errors: never[];
    }> {
        await this._ready;
        const result = await decode(data);
        
        return {
            channelData: result.channelData,
            samplesDecoded: result.length,
            sampleRate: result.sampleRate,
            errors: [],
        };
    }
    
    /**
     * Alias for decodeFile - each segment is a complete file.
     */
    async decode(data: Uint8Array): Promise<{
        channelData: Float32Array[];
        samplesDecoded: number;
        sampleRate: number;
        errors: never[];
    }> {
        return this.decodeFile(data);
    }
    
    /**
     * Reset is a no-op since we decode complete files.
     */
    async reset(): Promise<void> {
        // No-op - each decode is independent
    }
    
    /**
     * Free is a no-op since WASM memory is managed automatically.
     */
    async free(): Promise<void> {
        // No-op - WASM memory is managed by the runtime
    }
}
