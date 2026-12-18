import type { Analysis } from '@data/schema/nlp';
import { TokenLine } from './token-line';

function Truth({ value }: { value: boolean }) {
  return <span className="truth" data-value={value}>{String(value)}</span>;
}

function Proposition({ sentence, value }: { sentence: string; value: boolean }) {
  const notation = sentence.replace(/^exists /, '∃ ').replace(/^all /, '∀ ').replace('.', '. ');
  return <div className="proposition">
    <span>{sentence.startsWith('exists ') ? 'Some document' : 'Every document'}</span>
    <div><span title={sentence}>{notation}</span> <Truth value={value} /></div>
  </div>;
}

export function Evidence({ result }: { result: Analysis }) {
  const { documents, token, tokenizer, specification } = result;
  const matches = documents.filter(doc => doc.value).length;
  return <div className="study-results">
    <section className="corpus">
      <div className="result-heading">
        <div className="min-w-0">
          <p className="label">Corpus · last analysis</p>
          <h2 aria-live="polite">
            {matches} of {documents.length} {matches === 1 ? 'contains' : 'contain'} <em><bdi>{token}</bdi></em>
          </h2>
        </div>
        <span className="tokenizer">{tokenizer}</span>
      </div>
      <ol>
        {documents.map(doc => <li key={doc.id}>
          <code>{doc.id}</code>
          <TokenLine key={tokenizer + doc.source} doc={doc} />
          <div className="judgment"><Truth value={doc.value} />
            <span>{doc.matches} {doc.matches === 1 ? 'match' : 'matches'}</span>
          </div>
        </li>)}
      </ol>
      <p className="hint">Select a token to locate it in the text and inspect its byte range.</p>
    </section>
    <section className="interpretation">
      <p className="label">Logic · finite interpretation</p>
      <h2>What holds in this corpus?</h2>
      <p><code>{specification.predicate}(x)</code> means document <i>x</i> contains the exact token.</p>
      <div className="propositions">
        <Proposition sentence={specification.sentences[0]} value={result.some} />
        <Proposition sentence={specification.sentences[1]} value={result.all} />
      </div>
      <details>
        <summary>LogicFrame evidence · JSON</summary>
        <p className="mt-3">Admitted Language module · <code>{specification.module}</code></p>
        <pre>{JSON.stringify(result, null, 2)}</pre>
      </details>
    </section>
  </div>;
}
