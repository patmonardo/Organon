import { v4 as uuid } from 'uuid';
import type { ManagedTransaction } from 'neo4j-driver';
import type { FormOption, FormShapeRepo } from '../schema/form';
import { FormDBFormSchema } from '../schema/formdb';
import type { Neo4jConnection } from './neo4j-client';
import { jsonValue, numberValue, transaction } from './records';
import { representation } from './representation';

type Criteria = { name?: string; schemaId?: string; tags?: string[] };
type Props = Record<string, unknown>;

// Fields and layouts are private to a Form. Tags and schema definitions may
// be shared. Never traverse CONTAINS_FIELD when deleting the owned subtree.
const clearChildren = `
  OPTIONAL MATCH (fs)-[edge:HAS_TAG|IMPLEMENTS_SCHEMA]->()
  DELETE edge
  WITH DISTINCT fs
  OPTIONAL MATCH (fs)-[:HAS_FIELD|HAS_LAYOUT|HAS_OPTION]->(child)
  OPTIONAL MATCH (child)-[:HAS_OPTION|HAS_SECTION|HAS_ACTION]->(part)
  WITH fs, collect(DISTINCT child) + collect(DISTINCT part) AS owned
  FOREACH (node IN owned | DETACH DELETE node)
  WITH fs`;

// Keep native scalar values queryable, including false and zero. Maps and
// null cannot be used directly as Neo4j properties or MERGE identities.
function option({ value, label }: FormOption, ordinal: number) {
  const encoded = value === null || typeof value === 'object';
  return { value: encoded ? JSON.stringify(value) : value, encoded, label, ordinal };
}

function parameters(form: FormShapeRepo) {
  const { fields, options, tags, layout, data, dialectic, createdAt } = form;
  return {
    id: form.id, createdAt,
    props: {
      name: form.name, title: form.title ?? null, description: form.description ?? null,
      schemaId: form.schemaId ?? null, isValid: form.isValid ?? null, updatedAt: form.updatedAt,
      data: JSON.stringify(data) ?? null, dialectic: JSON.stringify(dialectic) ?? null,
      hasTags: !!tags, hasOptions: !!options,
    },
    tags: tags?.map(option) ?? [],
    options: options?.map(option) ?? [],
    fields: fields.map(({ options, validation, meta, ...field }, ordinal) => ({
      props: { ...field, ordinal, hasOptions: !!options, validation: JSON.stringify(validation) ?? null,
        meta: JSON.stringify(meta) ?? null },
      options: options?.map(option) ?? [],
    })),
    layouts: layout ? [layout].map(({ actions, sections, responsive, ...props }) => ({
      props: { ...props, responsive: JSON.stringify(responsive) ?? null, hasSections: !!sections, hasActions: !!actions },
      sections: sections?.map(({ fields, ...section }, ordinal) => ({ ...section, ordinal, hasFields: !!fields })) ?? [],
      actions: actions?.map((action, ordinal) => ({ ...action, ordinal })) ?? [],
    })) : [],
    membership: layout?.sections?.flatMap(section =>
      section.fields?.map((field, ordinal) => ({ section: section.id, field, ordinal })) ?? []) ?? [],
  };
}

const writeForm = `
  MERGE (fs:FormShape {id: $id})
  SET fs += $props, fs.createdAt = coalesce(fs.createdAt, $createdAt)
  ${clearChildren}
  FOREACH (schemaId IN CASE WHEN fs.schemaId IS NULL THEN [] ELSE [fs.schemaId] END |
    MERGE (definition:FormDefinition {id: schemaId})
    CREATE (fs)-[:IMPLEMENTS_SCHEMA]->(definition))
  FOREACH (tag IN [t IN $tags WHERE NOT t.encoded] |
    MERGE (t:FormTag {value: tag.value})
    CREATE (fs)-[:HAS_TAG {ordinal: tag.ordinal, label: tag.label}]->(t))
  FOREACH (tag IN [t IN $tags WHERE t.encoded] |
    MERGE (t:FormTag {jsonValue: tag.value})
    CREATE (fs)-[:HAS_TAG {ordinal: tag.ordinal, label: tag.label}]->(t))
  FOREACH (item IN $options |
    CREATE (fs)-[:HAS_OPTION]->(o:FormOption) SET o += item)
  FOREACH (item IN $fields |
    CREATE (fs)-[:HAS_FIELD]->(f:FormField) SET f += item.props
    FOREACH (opt IN item.options |
      CREATE (f)-[:HAS_OPTION]->(o:FormOption) SET o += opt))
  FOREACH (layout IN $layouts |
    CREATE (fs)-[:HAS_LAYOUT]->(l:FormLayout) SET l += layout.props
    FOREACH (section IN layout.sections |
      CREATE (l)-[:HAS_SECTION]->(s:FormSection) SET s += section)
    FOREACH (action IN layout.actions |
      CREATE (l)-[:HAS_ACTION]->(a:FormAction) SET a += action))
  WITH fs
  UNWIND $membership AS ref
  MATCH (fs)-[:HAS_FIELD]->(f:FormField {id: ref.field}),
        (fs)-[:HAS_LAYOUT]->(:FormLayout)-[:HAS_SECTION]->(s:FormSection {id: ref.section})
  CREATE (s)-[:CONTAINS_FIELD {ordinal: ref.ordinal}]->(f)`;

// Ordinals preserve declaration order independently of timestamps and the
// query planner. Older records have only createdAt and scalar tag values.
const readForm = `
  RETURN fs { .*,
    schemaId: coalesce(fs.schemaId, head([(fs)-[:IMPLEMENTS_SCHEMA]->(d:FormDefinition) | d.id])),
    tags: COLLECT {
      MATCH (fs)-[r:HAS_TAG]->(t:FormTag)
      RETURN { value: coalesce(t.value, t.jsonValue), encoded: t.jsonValue IS NOT NULL,
        label: coalesce(r.label, t.label, toString(t.value)) } ORDER BY r.ordinal },
    options: COLLECT { MATCH (fs)-[:HAS_OPTION]->(o:FormOption) RETURN properties(o) ORDER BY o.ordinal },
    fields: COLLECT {
      MATCH (fs)-[:HAS_FIELD]->(f:FormField)
      RETURN f { .*, options: COLLECT {
        MATCH (f)-[:HAS_OPTION]->(o:FormOption) RETURN properties(o) ORDER BY o.ordinal
      }} ORDER BY f.ordinal, f.createdAt },
    layout: head(COLLECT {
      MATCH (fs)-[:HAS_LAYOUT]->(l:FormLayout)
      RETURN l { .*,
        sections: COLLECT {
          MATCH (l)-[:HAS_SECTION]->(s:FormSection)
          RETURN s { .*, fields: COLLECT {
            MATCH (s)-[r:CONTAINS_FIELD]->(f:FormField)<-[:HAS_FIELD]-(fs)
            RETURN f.id ORDER BY r.ordinal
          }} ORDER BY s.ordinal, s.createdAt },
        actions: COLLECT {
          MATCH (l)-[:HAS_ACTION]->(a:FormAction)
          RETURN properties(a) ORDER BY a.ordinal, a.createdAt }
      } })
  } AS form`;

function decodeProps(props: Props): Props {
  const row: Props = {};
  for (const [key, value] of Object.entries(props)) {
    if (value == null) continue;
    if (['data', 'dialectic', 'validation', 'meta', 'responsive'].includes(key) ||
        (key === 'value' && props.encoded)) {
      row[key] = jsonValue(value, 'FormShape.' + key);
    } else if (Array.isArray(value)) {
      if (value.length || props['has' + key[0].toUpperCase() + key.slice(1)] || (key === 'fields' && !('hasFields' in props))) {
        row[key] = value.map(item => typeof item === 'string' ? item : decodeProps(item));
      }
    } else if (key === 'layout') {
      row[key] = decodeProps(value as Props);
    } else {
      row[key] = numberValue(value);
    }
  }
  return row;
}

async function read(tx: ManagedTransaction, criteria: Criteria & { id?: string }) {
  const where: string[] = [];
  if (criteria.id !== undefined) where.push('fs.id = $id');
  if (criteria.name) where.push('(toLower(fs.name) CONTAINS toLower($name) OR toLower(fs.title) CONTAINS toLower($name))');
  if (criteria.schemaId !== undefined) where.push(
    '(fs.schemaId = $schemaId OR EXISTS { MATCH (fs)-[:IMPLEMENTS_SCHEMA]->(:FormDefinition {id: $schemaId}) })');
  if (criteria.tags?.length) where.push(
    'ALL(v IN $tags WHERE EXISTS { MATCH (fs)-[:HAS_TAG]->(t:FormTag) WHERE t.value = v })');
  const query = 'MATCH (fs:FormShape) ' + (where.length ? 'WHERE ' + where.join(' AND ') : '') + readForm;
  const result = await tx.run(query, { ...criteria });
  return result.records.map(record => FormDBFormSchema.parse(decodeProps(record.get('form'))));
}

export class FormShapeRepository {
  constructor(private readonly connection: Neo4jConnection) {}

  async saveForm(shape: FormShapeRepo): Promise<FormShapeRepo> {
    const form = FormDBFormSchema.parse(representation({ ...shape, updatedAt: Date.now() }));
    return transaction(this.connection, 'WRITE', async tx => {
      await tx.run(writeForm, parameters(form));
      const [stored] = await read(tx, { id: form.id });
      if (!stored) throw new Error('Failed to save FormShape ' + form.id);
      return stored;
    });
  }

  getFormById(id: string): Promise<FormShapeRepo | null> {
    return transaction(this.connection, 'READ', async tx => (await read(tx, { id }))[0] ?? null);
  }

  findForms(criteria: Criteria = {}): Promise<FormShapeRepo[]> {
    return transaction(this.connection, 'READ', tx => read(tx, criteria));
  }

  getFormsBySchema(schemaId: string) {
    return this.findForms({ schemaId });
  }

  deleteForm(id: string): Promise<boolean> {
    return transaction(this.connection, 'WRITE', async tx => {
      const result = await tx.run(`MATCH (fs:FormShape {id: $id}) ${clearChildren} DETACH DELETE fs`, { id });
      return result.summary.counters.updates().nodesDeleted > 0;
    });
  }

  async cloneForm(sourceId: string, newId: string, newName?: string): Promise<FormShapeRepo | null> {
    const source = await this.getFormById(sourceId);
    if (!source) return null;
    const now = Date.now();
    const fresh = <T extends { id: string }>(item: T) => ({ ...item, id: uuid(), createdAt: now, updatedAt: now });
    const fields = source.fields.map(fresh);
    const ids = new Map(source.fields.map((field, i) => [field.id, fields[i].id]));
    const layout = source.layout;
    return this.saveForm({
      ...source, id: newId, name: newName || 'Copy of ' + source.name, createdAt: now, fields,
      layout: layout && {
        ...fresh(layout), actions: layout.actions?.map(fresh),
        sections: layout.sections?.map(s => ({ ...fresh(s), fields: s.fields?.map(id => ids.get(id)!) })),
      },
    });
  }
}
