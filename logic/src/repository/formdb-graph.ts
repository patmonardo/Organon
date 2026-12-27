import { resolveGivenForm, type FormDBSnapshot } from '../schema/formdb';
import type { Program } from '../schema/baseframe';
import { Column } from '../schema/dataframe';

type Label = 'FormShape' | 'FormField' | 'FormOption' | 'FormLayout' | 'FormSection'
  | 'FormAction' | 'FormTag' | 'Context' | 'Morph' | 'Entity' | 'Property' | 'Aspect';
type Node = {
  id: string; label: Label; key: string; name: string;
  type?: string; required?: boolean; maxLength?: number;
};
type Link = { id: string; source: string; kind: string; target: string; reason?: string; givenForm?: string };
export type FormDBGraph = { nodes: Node[]; links: Link[] };

// Local keys such as "name" and "submit" repeat across Forms. Scope child
// identities to their owner. Do not concatenate unescaped user identifiers.
function id(label: Label, key: string, parent?: string) {
  if (!key) throw new Error('Empty ' + label + ' id');
  return (parent ? parent + '/' : '') + label + '/' + encodeURIComponent(key);
}

export type FormDBGraphProjection<S> = (spec: S, graph: {
  add(label: Label, key: string, name: string, parent?: string, type?: string): Node;
  link(source: string, kind: string, target: string): void;
}) => string;

export function formDBGraph<S extends { id: string }>(
  db: FormDBSnapshot<S>, project?: FormDBGraphProjection<S>,
): FormDBGraph {
  const nodes = new Map<string, Node>();
  const links: Link[] = [];
  const occurrences = new Map<string, number>();
  function add(label: Label, key: string, name: string, parent?: string, type?: string) {
    const identity = id(label, key, parent);
    if (nodes.has(identity)) throw new Error('Duplicate FormDB Node ' + identity);
    const node: Node = { id: identity, label, key, name, type };
    nodes.set(identity, node);
    return node;
  }
  function link(source: string, kind: string, target: string, reason?: string, givenForm?: string) {
    // An unrelated record edit must not change the identity of this witness.
    const key = (givenForm ? encodeURIComponent(givenForm) + ':' : '') + source + ':' + kind + ':' + target;
    const index = occurrences.get(key) ?? 0;
    occurrences.set(key, index + 1);
    links.push({ id: key + ':' + index, source, kind, target, reason, givenForm });
  }

  // Mirror FormShapeRepository's Cypher, including section membership.
  for (const f of db.forms) {
    const form = add('FormShape', f.id, f.name).id;
    f.options?.forEach((option, i) => {
      link(form, 'HAS_OPTION', add('FormOption', String(i), option.label, form).id);
    });
    for (const field of f.fields) {
      const child = add('FormField', field.id, field.label ?? field.name ?? field.id, form, field.type);
      child.required = field.required ?? false;
      child.maxLength = field.validation?.maxLength;
      link(form, 'HAS_FIELD', child.id);
      field.options?.forEach((option, i) => {
        link(child.id, 'HAS_OPTION', add('FormOption', String(i), option.label, child.id).id);
      });
    }
    for (const tag of f.tags ?? []) {
      const key = JSON.stringify(tag.value);
      const target = id('FormTag', key);
      if (!nodes.has(target)) add('FormTag', key, tag.label);
      link(form, 'HAS_TAG', target);
    }
    const layout = f.layout;
    if (!layout) continue;
    const owner = add('FormLayout', layout.id, layout.title ?? layout.name ?? layout.id, form).id;
    link(form, 'HAS_LAYOUT', owner);
    for (const s of layout.sections ?? []) {
      const section = add('FormSection', s.id, s.title ?? s.name ?? s.id, owner).id;
      link(owner, 'HAS_SECTION', section);
      for (const key of s.fields ?? []) link(section, 'CONTAINS_FIELD', id('FormField', key, form));
    }
    for (const action of layout.actions ?? []) {
      link(owner, 'HAS_ACTION', add('FormAction', action.id, action.label ?? action.id, owner, action.type).id);
    }
  }

  // Follow explicit references only. A common name or dialectic phase does
  // not establish a relation between two Pillars.
  for (const c of db.contexts) {
    const context = add('Context', c.id, c.name ?? c.id, undefined, c.type);
    for (const e of c.entities) link(context.id, 'HAS_ENTITY', id('Entity', e.id));
  }
  for (const m of db.morphs) add('Morph', m.id, m.name ?? m.id, undefined, m.type);
  for (const e of db.entities) {
    const entity = add('Entity', e.id, e.name ?? e.id, undefined, e.type);
    link(entity.id, 'INSTANCE_OF', id('FormShape', e.formId));
    for (const p of e.particulars ?? []) link(entity.id, 'HAS_PARTICULAR', id('Entity', p.id));
  }
  for (const p of db.properties) {
    const property = add('Property', p.id, p.name ?? p.id, undefined, p.type);
    for (const e of p.facets.mediates?.fromEntities ?? []) link(id('Entity', e), 'HAS_PROPERTY', property.id);
    for (const a of p.facets.mediates?.toAspects ?? []) link(property.id, 'MEDIATES', id('Aspect', a));
  }
  for (const a of db.aspects) {
    const aspect = add('Aspect', a.id, a.name ?? a.id, undefined, a.type);
    const ground = a.facets.essentialRelation?.groundedIn;
    if (ground !== undefined) link(aspect.id, 'GROUNDED_IN', id('Morph', ground));
  }
  const specifications = new Map<string, string>();
  for (const spec of db.sdsl) {
    if (!project) throw new Error('Missing FormDB specification projection');
    if (specifications.has(spec.id)) throw new Error('Duplicate FormDB specification ' + spec.id);
    specifications.set(spec.id, project(spec, { add, link }));
  }
  const givenForms = new Set<string>();
  for (const given of db.givenForms) {
    const { id: key, principle, law, correspondences } = given;
    resolveGivenForm(db, given);
    if (givenForms.has(key)) throw new Error('Duplicate FormDB GivenForm ' + key);
    givenForms.add(key);
    const refs = {
      form: id('FormShape', principle.form), context: id('Context', principle.context),
      morph: id('Morph', principle.morph), entity: id('Entity', law.entity),
      property: id('Property', law.property), aspect: id('Aspect', law.aspect),
    };
    if (given.sdsl) link(refs.form, 'HAS_SDSL', specifications.get(given.sdsl)!, undefined, key);
    for (const t of principle.transitions) link(refs[t.from], 'PRINCIPLE', refs[t.to], t.mechanism, key);
    for (const t of law.transitions) link(refs[t.from], 'LAW', refs[t.to], t.mechanism, key);
    for (const c of correspondences) {
      link(refs[c.principleStage], 'CORRESPONDS_TO', refs[c.lawStage], c.principle, key);
    }
  }
  for (const { source, kind, target } of links) {
    if (!nodes.has(source) || !nodes.has(target)) {
      throw new Error('Unresolved FormDB Link ' + source + ' -' + kind + '-> ' + target);
    }
  }

  return { nodes: [...nodes.values()], links };
}

// The inline BaseFrame transport limits apply at sync time, never to a
// repository write. No facets, handlers or Entity values enter the columns.
export function baseFrameSource({ nodes: rows, links }: FormDBGraph): Pick<Program, 'nodes' | 'links'> {
  if (!rows.length) throw new Error('Empty FormDB has no BaseFrame source');
  function column(name: string, dtype: Column['dtype'], values: unknown[]) {
    return Column.parse({ name, dtype, values });
  }
  return {
    nodes: [
      ...(['id', 'label', 'key', 'name', 'type'] as const).map(key =>
        column(key, 'str', rows.map(n => n[key] ?? null))),
      column('required', 'bool', rows.map(n => n.required ?? null)),
      column('maxLength', 'f64', rows.map(n => n.maxLength ?? null)),
    ],
    links: links.length ? (['id', 'source', 'kind', 'target', 'reason', 'givenForm'] as const).map(key =>
      column(key, 'str', links.map(l => l[key] ?? null))) : [],
  };
}
