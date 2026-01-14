/**
 * Tests for @pojagi/opus-decoder-wasm
 * 
 * These tests verify the WASM module loads correctly and the API works.
 */

import { describe, it, expect, beforeAll } from 'vitest';
import { initialize, decode, getInfo, OggOpusDecoder } from '../ts/index.js';
import { readFileSync, existsSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const FIXTURES_DIR = join(__dirname, 'fixtures');

describe('opus-decoder-wasm', () => {
    beforeAll(async () => {
        await initialize();
    });

    describe('initialize', () => {
        it('should initialize without error', async () => {
            // Already initialized in beforeAll, but should be safe to call again
            await expect(initialize()).resolves.toBeUndefined();
        });
    });

    describe('OggOpusDecoder class', () => {
        it('should create decoder instance', () => {
            const decoder = new OggOpusDecoder();
            expect(decoder).toBeDefined();
            expect(decoder.ready).toBeInstanceOf(Promise);
        });

        it('should resolve ready promise', async () => {
            const decoder = new OggOpusDecoder();
            await expect(decoder.ready).resolves.toBeUndefined();
        });
    });

    describe('decode error handling', () => {
        it('should throw on empty input', async () => {
            const emptyData = new Uint8Array(0);
            await expect(decode(emptyData)).rejects.toThrow();
        });

        it('should throw on invalid data', async () => {
            const invalidData = new Uint8Array([1, 2, 3, 4, 5]);
            await expect(decode(invalidData)).rejects.toThrow();
        });

        it('should throw on truncated Ogg header', async () => {
            // Valid Ogg magic but truncated
            const truncated = new Uint8Array([
                0x4f, 0x67, 0x67, 0x53, // "OggS"
                0x00, 0x02, // version, flags
            ]);
            await expect(decode(truncated)).rejects.toThrow();
        });
    });

    describe('getInfo error handling', () => {
        it('should throw on empty input', async () => {
            const emptyData = new Uint8Array(0);
            await expect(getInfo(emptyData)).rejects.toThrow();
        });

        it('should throw on invalid data', async () => {
            const invalidData = new Uint8Array([1, 2, 3, 4, 5]);
            await expect(getInfo(invalidData)).rejects.toThrow();
        });
    });

    describe('decode mono.opus', () => {
        const fixturePath = join(FIXTURES_DIR, 'mono.opus');
        
        it.skipIf(!existsSync(fixturePath))('should decode mono file', async () => {
            const data = readFileSync(fixturePath);
            const result = await decode(new Uint8Array(data));

            expect(result.sampleRate).toBe(48000);
            expect(result.numberOfChannels).toBe(1);
            expect(result.channelData).toHaveLength(1);
            expect(result.length).toBeGreaterThan(0);

            // Verify channel data is Float32Array
            expect(result.channelData[0]).toBeInstanceOf(Float32Array);
            expect(result.channelData[0].length).toBe(result.length);

            // 0.5 seconds at 48kHz = 24000 samples (approximately)
            expect(result.length).toBeGreaterThan(20000);
            expect(result.length).toBeLessThan(30000);
        });

        it.skipIf(!existsSync(fixturePath))('should get info for mono file', async () => {
            const data = readFileSync(fixturePath);
            const info = await getInfo(new Uint8Array(data));

            expect(info.channels).toBe(1);
            expect(info.preSkip).toBeGreaterThan(0);
            expect(info.finalGranulePosition).toBeGreaterThan(0n);
            expect(info.expectedOutputSamples).toBeGreaterThan(0n);
        });
    });

    describe('decode stereo.opus', () => {
        const fixturePath = join(FIXTURES_DIR, 'stereo.opus');
        
        it.skipIf(!existsSync(fixturePath))('should decode stereo file', async () => {
            const data = readFileSync(fixturePath);
            const result = await decode(new Uint8Array(data));

            expect(result.sampleRate).toBe(48000);
            expect(result.numberOfChannels).toBe(2);
            expect(result.channelData).toHaveLength(2);
            expect(result.length).toBeGreaterThan(0);

            // Verify both channels
            for (let i = 0; i < 2; i++) {
                expect(result.channelData[i]).toBeInstanceOf(Float32Array);
                expect(result.channelData[i].length).toBe(result.length);
            }

            // 0.5 seconds at 48kHz = 24000 samples (approximately)
            expect(result.length).toBeGreaterThan(20000);
            expect(result.length).toBeLessThan(30000);
        });

        it.skipIf(!existsSync(fixturePath))('should get info for stereo file', async () => {
            const data = readFileSync(fixturePath);
            const info = await getInfo(new Uint8Array(data));

            expect(info.channels).toBe(2);
            expect(info.preSkip).toBeGreaterThan(0);
            expect(info.channelMappingFamily).toBe(0); // Simple stereo
        });
    });

    describe('OggOpusDecoder.decodeFile', () => {
        const fixturePath = join(FIXTURES_DIR, 'stereo.opus');

        it.skipIf(!existsSync(fixturePath))('should decode via class API', async () => {
            const decoder = new OggOpusDecoder();
            await decoder.ready;

            const data = readFileSync(fixturePath);
            const result = await decoder.decodeFile(new Uint8Array(data));

            expect(result.sampleRate).toBe(48000);
            expect(result.samplesDecoded).toBeGreaterThan(0);
            expect(result.channelData).toHaveLength(2);
            expect(result.errors).toHaveLength(0);
        });
    });

    describe('sample count accuracy (RFC 7845)', () => {
        const fixturePath = join(FIXTURES_DIR, 'mono.opus');

        it.skipIf(!existsSync(fixturePath))('decoded samples should match expectedOutputSamples', async () => {
            const data = readFileSync(fixturePath);
            const info = await getInfo(new Uint8Array(data));
            const result = await decode(new Uint8Array(data));

            // The decoded sample count should match what the granule position says
            const expectedSamples = Number(info.expectedOutputSamples);
            expect(result.length).toBe(expectedSamples);
        });
    });
});
