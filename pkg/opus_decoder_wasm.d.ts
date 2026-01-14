/* tslint:disable */
/* eslint-disable */

export class DecodeResult {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Get channel data as a Float32Array.
   */
  getChannelData(channel: number): Float32Array;
  /**
   * Get the sample rate (always 48000 for Opus).
   */
  readonly sampleRate: number;
  /**
   * Get the number of samples per channel.
   */
  readonly samplesPerChannel: number;
  /**
   * Get the number of channels.
   */
  readonly channels: number;
}

export class OggOpusInfo {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
  readonly outputGain: number;
  readonly packetCount: number;
  readonly inputSampleRate: number;
  readonly channelMappingFamily: number;
  readonly finalGranulePosition: bigint;
  readonly expectedOutputSamples: bigint;
  readonly channels: number;
  readonly preSkip: number;
}

/**
 * Decode a complete Ogg/Opus file.
 *
 * This function properly handles RFC 7845 compliance:
 * - Reads OpusHead for pre-skip and channel mapping
 * - Discards pre-skip samples at the beginning
 * - Discards samples after final granule position (end trimming)
 *
 * # Arguments
 * * `data` - Complete Ogg/Opus file as a byte array
 *
 * # Returns
 * DecodeResult with channel data, or throws on error.
 */
export function decodeOggOpus(data: Uint8Array): DecodeResult;

/**
 * Get information about an Ogg/Opus file without fully decoding.
 */
export function getOggOpusInfo(data: Uint8Array): OggOpusInfo;

/**
 * Initialize panic hook for better error messages in WASM.
 */
export function init(): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_decoderesult_free: (a: number, b: number) => void;
  readonly __wbg_oggopusinfo_free: (a: number, b: number) => void;
  readonly decodeOggOpus: (a: number, b: number) => [number, number, number];
  readonly decoderesult_channels: (a: number) => number;
  readonly decoderesult_getChannelData: (a: number, b: number) => [number, number];
  readonly decoderesult_sampleRate: (a: number) => number;
  readonly decoderesult_samplesPerChannel: (a: number) => number;
  readonly getOggOpusInfo: (a: number, b: number) => [number, number, number];
  readonly init: () => void;
  readonly oggopusinfo_channelMappingFamily: (a: number) => number;
  readonly oggopusinfo_channels: (a: number) => number;
  readonly oggopusinfo_expectedOutputSamples: (a: number) => bigint;
  readonly oggopusinfo_finalGranulePosition: (a: number) => bigint;
  readonly oggopusinfo_inputSampleRate: (a: number) => number;
  readonly oggopusinfo_outputGain: (a: number) => number;
  readonly oggopusinfo_packetCount: (a: number) => number;
  readonly oggopusinfo_preSkip: (a: number) => number;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_externrefs: WebAssembly.Table;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
