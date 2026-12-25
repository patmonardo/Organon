import { GdsLanguageOperations } from '@organon/logic';
import { directCollect } from './direct-collect';

export const tokenize = directCollect(GdsLanguageOperations.tokenize, ({ text }, { tokens }) => {
  // Kernel spans are UTF-8 byte ranges, not JS string indices.
  const bytes = new TextEncoder().encode(text);
  const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
  let cursor = 0;
  for (const token of tokens) {
    const { start, end } = token;
    if (start < cursor || end <= start || end > bytes.length ||
        /[^\p{White_Space}]/u.test(decoder.decode(bytes.subarray(cursor, start))) ||
        decoder.decode(bytes.subarray(start, end)) !== token.text) {
      throw new Error('Language token spans disagree with the source text.');
    }
    cursor = end;
  }
  if (/[^\p{White_Space}]/u.test(decoder.decode(bytes.subarray(cursor)))) {
    throw new Error('Language tokens omit trailing text.');
  }
});

export const parse = directCollect(GdsLanguageOperations.parse, ({ grammar }, { readings }) => {
  const start = grammar.trimStart().match(/^[A-Za-z][A-Za-z0-9_]*/)?.[0];
  if (!start || readings.some(r => r.features.TYPE !== start)) {
    throw new Error('Language reading disagrees with the start category.');
  }
});
