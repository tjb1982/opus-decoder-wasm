import { defineConfig } from 'vitest/config';
import { readFileSync } from 'fs';
import { join } from 'path';

export default defineConfig({
    test: {
        globals: false,
        environment: 'node',
        include: ['tests/**/*.test.ts'],
        // Setup file to initialize WASM
        setupFiles: ['./tests/setup.ts'],
    },
});
