import { defineConfig } from 'vitest/config';
import tsconfig from './tsconfig.json';
import path from 'path';

// Create an alias object from the paths in tsconfig.json
const alias = Object.fromEntries(
  // For Each Path in tsconfig.json
  Object.entries(tsconfig.compilerOptions.paths).map(([key, [value]]) => [
    // Remove the "/*" from the key and resolve the path
    key.replace('/*', ''),
    // Remove the "/*" from the value Resolve the relative path
    path.resolve(__dirname, value.replace('/*', '')),
  ]),
);

export default defineConfig({
  resolve: {
    // Studio has its own install. Its components and the test renderer need
    // one React dispatcher, including hooks used by Next links.
    dedupe: ['react', 'react-dom', 'next'],
    alias: { ...alias, "@sdk": path.resolve(__dirname, "src") },
  },
  test: {
    environment: 'node',
    include: ['test/**/*.test.ts', 'test/**/*.spec.ts', 'test/**/*.test.tsx', 'test/**/*.spec.tsx'],
    exclude: ['node_modules', 'dist'],
    globals: true,
  },
});
