import { createHash } from 'node:crypto';
import { z } from 'zod';

const text = z.string().min(1);
const count = z.number().int().nonnegative();
const layer = z.object({ guideline: text, accepted: count, refused: count });

export const CorpusStudy = z.object({
  documents: count, annotations: count,
  annotation: z.object({
    document: text, text, tag: z.literal('UNK'), unit: z.literal('byte'), start: count, end: count,
  }),
  original: layer.extend({ ground: text }),
  revised: layer.extend({ compatibility: z.literal('conservative'), stale: z.array(text), conformant: z.literal(true) }),
}).refine(({ annotation, annotations, original, revised }) => {
  const bytes = new TextEncoder().encode(annotation.text);
  return annotation.end <= bytes.length && new TextDecoder().decode(bytes.slice(annotation.start, annotation.end)) === 'loudly' &&
    original.accepted + 1 === annotations && original.refused === 1 && original.ground.includes(annotation.tag) &&
    revised.accepted === annotations && revised.refused === 0 && revised.guideline !== original.guideline &&
    revised.stale.length === 1 && revised.stale[0] === original.guideline;
}, 'The two guideline checks must account for the same annotations.');

const document = z.object({ id: text, text });
export const LanguageStudy = z.object({
  fingerprint: z.string().regex(/^[a-f0-9]{64}$/),
  rows: z.array(document.extend({ decision: z.boolean().nullable(), source: text })).length(3),
}).refine(({ rows }) => new Set(rows.map(row => row.id)).size === 3 &&
  rows.every(row => row.source === 'sha256:' + createHash('sha256').update(row.text).digest('hex')) &&
  rows.find(row => row.text === 'unassessed')?.decision === null &&
  rows.find(row => row.text === 'café')?.decision === false &&
  rows.find(row => row.text === 'judgment')?.decision === true,
'Each of the three decisions needs its own document and source.');

export const LogicStudy = z.object({
  rows: z.array(document.extend({ length: count, long: z.boolean() })).length(2),
  claims: z.tuple([
    z.object({ formula: z.literal('all x.Long(x)'), truth: z.boolean() }),
    z.object({ formula: z.literal('exists x.Long(x)'), truth: z.boolean() }),
  ]),
}).refine(({ rows, claims }) => rows[0].id !== rows[1].id &&
  ['café', 'judgment'].every(word => rows.some(r => r.text === word)) &&
  rows.every(r => r.length === Array.from(r.text).length && r.long === (r.length > 7)) &&
  claims[0].truth === rows.every(r => r.long) && claims[1].truth === rows.some(r => r.long),
'The domain, extension and two quantified sentences must agree.');
