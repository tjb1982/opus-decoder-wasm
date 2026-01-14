/**
 * Vitest setup file - initialize WASM module for Node.js environment
 */
import { readFileSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));

// Override global fetch to handle file:// URLs for WASM loading
const originalFetch = globalThis.fetch;

globalThis.fetch = async (input: RequestInfo | URL, init?: RequestInit): Promise<Response> => {
    const url = input instanceof Request ? input.url : input.toString();
    
    // Handle file:// URLs 
    if (url.startsWith('file://')) {
        const filePath = fileURLToPath(url);
        const buffer = readFileSync(filePath);
        const arrayBuffer = buffer.buffer.slice(buffer.byteOffset, buffer.byteOffset + buffer.byteLength);
        
        return new Response(arrayBuffer, {
            status: 200,
            headers: {
                'Content-Type': 'application/wasm'
            }
        });
    }
    
    // For other URLs, use original fetch
    return originalFetch(input, init);
};

