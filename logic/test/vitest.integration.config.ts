import { defineConfig } from 'vitest/config';
import { alias } from '../vitest.config';

export default defineConfig({
  resolve: { alias },
  test: {
    environment: 'node',
    include: ['test/integration/**/*.test.ts', 'test/integration/**/*.spec.ts'],
    globals: true,
  },
});
