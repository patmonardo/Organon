import { defineConfig } from 'vitest/config';
import { resolve } from 'node:path';
import tsconfig from './tsconfig.json';

// Each directory alias also resolves its index for bare imports.
export const alias = Object.fromEntries(
  Object.entries(tsconfig.compilerOptions.paths)
    .filter(([key]) => key.endsWith('/*'))
    .map(([key, [target]]) => [key.slice(0, -2), resolve(__dirname, target.slice(0, -2))]),
);

export default defineConfig({
  resolve: { alias },
  test: {
    environment: 'node',
    include: ['test/**/*.test.ts', 'test/**/*.spec.ts'],
    exclude: ['test/absolute', 'test/relative', 'test/integration/**'],
    globals: true,
  },
});
