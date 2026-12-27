import neo4j, { type ManagedTransaction } from 'neo4j-driver';
import { v4 as uuid } from 'uuid';
import type { z } from 'zod';
import type { Neo4jConnection } from './neo4j-client';
import { representation } from './representation';

type Label = 'Context' | 'Morph' | 'Entity' | 'Property' | 'Aspect';
type Props = Record<string, unknown>;
type Criteria = { id?: string; type?: string; tags?: string[]; inputType?: string; outputType?: string };

export function numberValue(value: unknown) {
  return neo4j.isInt(value) ? value.toNumber() : value;
}

// Both get and find use the same decoder. A damaged JSON column must not
// silently turn into an empty set of laws or a default transformation.
export function jsonValue(value: unknown, column: string) {
  if (typeof value !== 'string') return value;
  try { return JSON.parse(value); }
  catch { throw new Error('Invalid FormDB JSON in ' + column); }
}

export async function transaction<T>(connection: Neo4jConnection, mode: 'READ' | 'WRITE',
  run: (tx: ManagedTransaction) => Promise<T>): Promise<T> {
  const session = connection.getSession({ defaultAccessMode: mode });
  try {
    return await (mode === 'WRITE' ? session.executeWrite(run) : session.executeRead(run));
  } finally { await session.close(); }
}

// Keep the existing Neo4j labels, JSON columns, Morph composition columns
// and Law tag relationships. The Zod object owns the list of record fields.
const jsonColumns = new Set(['state', 'signature', 'facets', 'meta', 'entities',
  'relations', 'config', 'particulars', 'values', 'tags']);

export class PillarRecords<S extends z.ZodObject> {
  constructor(private readonly connection: Neo4jConnection, private readonly label: Label,
    private readonly schema: S) {}

  private get linkedTags() {
    return this.label === 'Entity' || this.label === 'Property' || this.label === 'Aspect';
  }

  private encode(record: Props) {
    const props: Props = {};
    for (const key of Object.keys(this.schema.shape)) {
      const value = record[key];
      if (key === 'tags' && this.linkedTags) {
        props.hasTags = value !== undefined;
      } else if (key === 'composition') {
        const composition = value as Props;
        props.compositionKind = composition.kind;
        props.compositionMode = composition.mode ?? null;
        props.compositionSteps = JSON.stringify(composition.steps);
      } else {
        props[key] = value === undefined ? null : jsonColumns.has(key) ? JSON.stringify(value) : value;
      }
    }
    return props;
  }

  private decode(props: Props, tags: string[]): z.output<S> {
    const row: Props = {};
    for (const key of Object.keys(this.schema.shape)) {
      const value = props[key];
      if (key === 'tags' && this.linkedTags) {
        if (tags.length || props.hasTags !== false) row.tags = tags;
      } else if (key === 'composition') {
        row.composition = { kind: props.compositionKind, mode: props.compositionMode,
          steps: jsonValue(props.compositionSteps, 'Morph.compositionSteps') };
      } else if (key === 'values') {
        // Legacy Entity nodes may contain empirical values. Leave them in Model.
        row.values = {};
      } else if (value != null) {
        row[key] = jsonColumns.has(key) ? jsonValue(value, this.label + '.' + key) : numberValue(value);
      }
    }
    return this.schema.parse(row);
  }

  async save(input: Partial<z.output<S>>): Promise<z.output<S>> {
    const data: Props = input;
    const now = Date.now();
    const record = this.schema.parse(representation({
      ...data, id: data.id ?? uuid(), createdAt: data.createdAt ?? now, updatedAt: now,
    }));
    const { createdAt, ...props } = this.encode(record);
    return transaction(this.connection, 'WRITE', async tx => {
      const result = await tx.run(`
        MERGE (n:${this.label} {id: $props.id})
        SET n += $props, n.createdAt = coalesce(n.createdAt, $createdAt)
        RETURN properties(n) AS props`, { props, createdAt });
      const tags = (record.tags ?? []) as string[];
      if (this.linkedTags) {
        await tx.run(`
          MATCH (n:${this.label} {id: $id})
          OPTIONAL MATCH (n)-[r:HAS_TAG]->(:Tag)
          DELETE r
          WITH DISTINCT n
          UNWIND $tags AS tag
          MERGE (t:Tag {name: tag.name})
          CREATE (n)-[:HAS_TAG {ordinal: tag.ordinal}]->(t)`,
          { id: props.id, tags: tags.map((name, ordinal) => ({ name, ordinal })) });
      }
      return this.decode(result.records[0].get('props'), tags);
    });
  }

  async get(id: string) {
    return (await this.find({ id }))[0] ?? null;
  }

  async find(criteria: Criteria): Promise<z.output<S>[]> {
    const where: string[] = [];
    for (const key of ['id', 'type', 'inputType', 'outputType'] as const) {
      if (criteria[key] !== undefined) where.push(`n.${key} = $${key}`);
    }
    if (this.linkedTags && criteria.tags?.length) {
      where.push('ALL(name IN $tags WHERE EXISTS { MATCH (n)-[:HAS_TAG]->(t:Tag) WHERE t.name = name })');
    }
    const query = `MATCH (n:${this.label})
      ${where.length ? 'WHERE ' + where.join(' AND ') : ''}
      ${this.linkedTags ? `OPTIONAL MATCH (n)-[r:HAS_TAG]->(t:Tag)
        WITH n, t ORDER BY r.ordinal
        RETURN properties(n) AS props, collect(t.name) AS tags` :
        'RETURN properties(n) AS props, [] AS tags'}`;
    return transaction(this.connection, 'READ', async tx => {
      const result = await tx.run(query, { ...criteria });
      return result.records.map(row => this.decode(row.get('props'), row.get('tags')));
    });
  }

  async remove(id: string) {
    return transaction(this.connection, 'WRITE', async tx => {
      const result = await tx.run(`MATCH (n:${this.label} {id: $id}) DETACH DELETE n`, { id });
      return result.summary.counters.updates().nodesDeleted > 0;
    });
  }
}
