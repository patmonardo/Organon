import { resolve } from 'node:path';
import { defineConfig } from 'vitest/config';
import tsconfig from './tsconfig.json' with { type: 'json' };

const alias = Object.fromEntries(Object.entries(tsconfig.compilerOptions.paths)
  .map(([key, [file]]) => [key.replace('/*', ''), resolve(file.replace('/*', ''))]));

export default defineConfig({ resolve: { alias } });
