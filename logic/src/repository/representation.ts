// JSON snapshots deliberately exclude live handlers and runtime resources.
export function representation(input: unknown): unknown {
  const json = JSON.stringify(input, function (key, value) {
    if (typeof value === 'function' || typeof value === 'symbol' ||
        (typeof value === 'number' && !Number.isFinite(value)) ||
        (this[key] instanceof Date || this[key] instanceof Map || this[key] instanceof Set)) {
      throw new Error('FormDB expects JSON representation records');
    }
    return value;
  });
  return JSON.parse(json);
}
