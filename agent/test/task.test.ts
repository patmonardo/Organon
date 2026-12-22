import { describe, it, expect } from 'vitest';
import { task } from '../src/index.js';

describe('@organon/agent', () => {
  it('exports task', () => {
    expect(task).toBe('task');
  });
});
