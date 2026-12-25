import { GdsCorpusOperations } from '@organon/logic';
import { directCollect } from './direct-collect';

// Check the positional dictionary against each original document. Duplicate
// texts still occupy distinct rows. No word can be omitted or counted twice.
export const wordIndex = directCollect(GdsCorpusOperations.wordIndex, ({ documents }, { terms, positions }) => {
  if (documents.length !== positions.length || new Set(terms).size !== terms.length) {
    throw new Error('Corpus word index has inconsistent rows or duplicate terms.');
  }
  const encoder = new TextEncoder();
  const decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true });
  const seen = new Set<number>();
  let count = 0;
  for (const [i, row] of positions.entries()) {
    const text = encoder.encode(documents[i]);
    let cursor = 0;
    if (row.length % 3 || (count += row.length / 3) > 250000) throw new Error('Invalid Corpus positions.');
    for (let j = 0; j < row.length; j += 3) {
      const id = row[j], start = row[j + 1], end = row[j + 2];
      const word = decoder.decode(text.subarray(start, end));
      if (start < cursor || (j > 0 && start === cursor) || end > text.length ||
          !/^[\p{L}\p{N}][\p{L}\p{M}\p{N}]*$/u.test(word) || word.toLowerCase() !== terms[id] ||
          /[\p{L}\p{N}]/u.test(decoder.decode(text.subarray(cursor, start)))) {
        throw new Error('Corpus word span disagrees with document ' + i + '.');
      }
      seen.add(id);
      cursor = end;
    }
    if (/[\p{L}\p{N}]/u.test(decoder.decode(text.subarray(cursor)))) {
      throw new Error('Corpus word index omitted text in document ' + i + '.');
    }
  }
  if (seen.size !== terms.length) throw new Error('Corpus word index contains unused terms.');
});
