import { provider, type Review as Prepared } from '@data/schema/doctrine';

export function Review({ result: { model, review } }: { result: Prepared }) {
  const feature = (name: string) => model.features.find(f => f.name === name);
  return (
    <section>
      <p className="label">AppFrame</p>
      <h2>Dependency review</h2>
      <p className="mt-2 text-sm">Prepared with <code>{provider}</code> providing <strong>{feature(provider)?.provides}</strong>.</p>
      <ul className="links">
        {review.links.map(({ provider, feature: reader, typing }) => (
          <li key={provider + reader}>
            <div>
              <b>{provider} <span aria-label="supplies" className="arrow">→</span> {reader}</b>
              <p className="text-sm">Provides {feature(provider)?.provides} · Requires {feature(reader)?.requires}</p>
            </div>
            <span className="status" data-typing={typing.status}>{typing.status}</span>
          </li>
        ))}
      </ul>
      <details>
        <summary>Kernel review · JSON</summary>
        <pre>{JSON.stringify(review, null, 2)}</pre>
      </details>
    </section>
  );
}
