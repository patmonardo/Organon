// Exemplar 034 also contains Studio exercises without recorded Rust results.
export function observationNotation(queries: readonly string[]) {
  function reading(name: string, marker: string) {
    const matches = queries.filter(query => query.includes(marker));
    if (matches.length !== 1) {
      throw new Error(`Exemplar 034 requires one ${name} GQL reading. Found ${matches.length}.`);
    }
    return matches[0];
  }

  const walks = reading('Token walk', 'HAS_LEMMA');
  const surprisal = reading('unigram', 'count(t.word)');
  if (walks === surprisal) throw new Error('Exemplar 034 requires separate walk and unigram readings.');
  return { walks, surprisal };
}
