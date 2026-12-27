import { expect, it } from 'vitest';
import { execFileSync } from 'node:child_process';
import { FormDB, formCall, GdsTsjsonResponseSchema } from '@organon/logic';
import { existsSync } from 'node:fs';
import { resolve } from 'node:path';
import { createAgentApi } from '../src/sdsl/agent.generated';
import { RecordedFormSchema } from '../src/sdsl/form-reflection';
import { notation, parseGql } from '../src/sdsl/baseframe';
import { modelDataFor } from '../src/sdsl/record';
import { inspectFormPillar, ModelFormDB } from '../src/sdsl/formdb';
import pillars from '../../logic/examples/formdb.json';
import { workbench } from '../workbench/idea';

const record = workbench.components[0];
if (record.kind !== 'record') throw new Error('Expected a Workbench record.');
const declaration = { ...record.record, requiresModelData: true };
const supplierRepository = new ModelFormDB({
  ...pillars,
  sdsl: [declaration],
  givenForms: pillars.givenForms.map(form => ({ ...form, sdsl: declaration.id })),
});
const example = supplierRepository.toJSON();
const source = supplierRepository.givenForm('supplier.contact')!;
const species = source.sdsl!;
const formDBProgram = supplierRepository.program(source.given.id);
const cli = resolve('../target/debug/tsjson_cli');
const agent = createAgentApi({
  name: 'tsjson_cli', mode: 'live',
  async run({ input }) {
    const reply = execFileSync(cli, [], { input: JSON.stringify(input), encoding: 'utf8' });
    const result = GdsTsjsonResponseSchema.parse(JSON.parse(reply));
    return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
  },
});

const paths = [
  `MATCH (s:FormShape)-[a:PRINCIPLE]->(c:Context)-[b:PRINCIPLE]->(m:Morph)
        -[r:CORRESPONDS_TO]->(x:Aspect)<-[d:LAW]-(p:Property)<-[e:LAW]-(n:Entity)
        WHERE a.givenForm = b.givenForm AND b.givenForm = r.givenForm
          AND r.givenForm = d.givenForm AND d.givenForm = e.givenForm
        RETURN s.name AS form, c.name AS context, m.name AS morph,
          n.name AS entity, p.name AS property, x.name AS aspect`,
  `MATCH (s)-[r:CORRESPONDS_TO]->(t)
        RETURN s.name AS principle, t.name AS effect, r.reason AS reason`,
  `MATCH (s:FormShape)-[r:HAS_SDSL]->(d:Entity)-[m:HAS_MODEL]->(p:Property)-[f:HAS_FEATURE]->(x:Property)
        RETURN d.name AS specification, p.name AS model, x.name AS feature, x.required AS required`,
  `MATCH (s:FormShape)-[r:HAS_FIELD]->(f:FormField)
        RETURN s.name AS form, f.key AS field, f.required AS required, f.maxLength AS maximum`,
].map(query => parseGql(query, supplierRepository.baseFrame()));

it('inspects the requested GivenForm by identity in a multi-application Program', () => {
  const app = formDBProgram.applicationForms![0];
  const other = { ...app, name: 'other', specifications: {} };
  const program = { ...formDBProgram, applicationForms: [other, app] };
  expect(inspectFormPillar(source, program, 'context')).toMatchObject({
    record: source.context, counterpart: 'property', binding: source.context.id,
  });
  expect(() => inspectFormPillar(source, { ...program, applicationForms: [other] }, 'context'))
    .toThrow(/reference for context/);
});

it('shows each Pillar alongside its counterpart and its part of the GDSL Program', () => {
  for (const { principleStage, lawStage } of source.given.correspondences) {
    const principle = inspectFormPillar(source, formDBProgram, principleStage);
    const effect = inspectFormPillar(source, formDBProgram, lawStage);
    expect(principle.counterpart).toBe(lawStage);
    expect(effect.counterpart).toBe(principleStage);
    for (const reading of [principle, effect]) {
      const excerpt = reading.projection;
      expect(formDBProgram).toMatchObject(excerpt);
      expect(excerpt.applicationForms[0].specifications[reading.key]).toBe(reading.record.id);
    }
  }
});

it.skipIf(!existsSync(cli))('prepares the GivenForm in the Rust Form Server', () => {
  const request = formCall('preview', {
    user: { username: 'tester' }, databaseId: 'formdb', program: formDBProgram,
  });
  const result = execFileSync(cli, [], { input: JSON.stringify(request), encoding: 'utf8' });
  expect(GdsTsjsonResponseSchema.parse(JSON.parse(result))).toMatchObject({
    ok: true, op: 'preview', data: {
      state: 'ready_for_evaluation', selectedForms: ['supplier.contact'],
      logicBinding: { name: species.id, sourceFeature: { origin: 'sdsl', index: 0 } },
      givenForms: [{
        application_form: 'supplier.contact', monadic_evaluation: 'Pending',
        principle_shape: 'supplier', principle_context: 'ordering', principle_morph: 'normalize',
        effect_entity: 'supplier', effect_property: 'email', effect_aspect: 'contact',
      }],
    },
  });
});

it.skipIf(!existsSync(cli))('retains the FormDB references in the evaluated Form and its recording', async () => {
  const result = await agent.form.evaluate({
    user: { username: 'tester' }, databaseId: 'formdb', graphName: 'orders', program: formDBProgram,
  });
  if (!result.ok) throw result.error;
  const record = RecordedFormSchema.parse(result.output);
  const [row] = record.pre_eval.given_forms;
  expect(row.monadic_evaluation).toBe('Succeeded');
  expect(row.effect_aspect).toBe('contact');
  expect(record.contract.application_forms[0].features).toEqual(['supplier.name', 'supplier.email', 'supplier.address']);
  expect(record.linked_form?.linkReport.logicBinding?.name).toBe(species.id);
  const other = structuredClone(record);
  other.linked_form!.linkReport.logicBinding!.name = 'other';
  expect(RecordedFormSchema.safeParse(other).success).toBe(false);
  row.effect_aspect = 'aspect::orders';
  expect(RecordedFormSchema.safeParse(record).success).toBe(false);
});

it.skipIf(!existsSync(cli))('refuses incomplete or silently normalized FormDB references at the Rust gateway', () => {
  for (const value of [undefined, ' email ', '']) {
    const request = formCall('preview', {
      user: { username: 'tester' }, databaseId: 'formdb', program: structuredClone(formDBProgram),
    });
    const specs = request.program.applicationForms![0].specifications!;
    if (value === undefined) delete specs['effect.property'];
    else specs['effect.property'] = value;
    const result = execFileSync(cli, [], { input: JSON.stringify(request), encoding: 'utf8' });
    expect(JSON.parse(result)).toMatchObject({ ok: false, error: { message: expect.stringContaining('effect.property') } });
  }
});

it.skipIf(!existsSync(cli))('collects the six pillars and their correspondences, fields and SDSL through Rust', async () => {
  const counts = [1, source.given.correspondences.length, source.form.fields.length, species.features.length];
  for (const [i, program] of paths.entries()) {
    const result = await agent.collections.baseframe.collect({ user: { username: 'tester' }, databaseId: 'formdb', program });
    if (!result.ok) throw result.error;
    expect(result.output.table.rows).toHaveLength(counts[i]);
    expect(result.output.bindings).toHaveLength(counts[i]);
    if (i === 0) expect(result.output.table.rows[0]).toEqual({
      form: source.form.name, context: source.context.name, morph: source.morph.name,
      entity: source.entity.name, property: source.property.name, aspect: source.aspect.name,
    });
  }
});

it('keeps analysis plans out of the record repository', () => {
  const withAnalysis = modelDataFor({ ...species, plans: [{ id: 'fit', modelId: 'supplier', label: 'Fit' }] });
  expect(withAnalysis?.repository.plans).toEqual([]);
  expect(withAnalysis?.declaration.plans?.[0].id).toBe('fit');
  expect(modelDataFor({ ...species, requiresModelData: false })).toBeUndefined();
  expect(modelDataFor({ ...species, requiresModelData: undefined })).toBeUndefined();
});

it('walks all six Pillars in a single GivenForm', () => {
  for (const program of paths) expect(parseGql(notation(program), program)).toEqual(program);
  const { path } = paths[0];
  expect([path.start.label, ...path.links.map(h => h.target.label)])
    .toEqual(['FormShape', 'Context', 'Morph', 'Aspect', 'Property', 'Entity']);
});

// Opt in explicitly. Only the supplied fixture is staged. No seed, reset or
// commit is involved, and matches cannot escape this transaction's namespace.
it.skipIf(process.env.ORGANON_FORMDB_NEO4J !== '1')('compares Neo4j Cypher with the Rust BaseFrame results', async () => {
  const { defaultConnection } = await import('../../logic/src/repository/neo4j-client');
  const { nodes, links } = new ModelFormDB(example).graph();
  const scope = crypto.randomUUID();
  const session = defaultConnection.getSession();
  const tx = session.beginTransaction({ timeout: 20000 });
  try {
    for (const label of new Set(nodes.map(node => node.label))) {
      expect(label).toMatch(/^[a-zA-Z]+$/);
      await tx.run('UNWIND $rows AS row CREATE (n:FormDBStudy:' + label + ') SET n = row, n.scope = $scope',
        { rows: nodes.filter(node => node.label === label), scope });
    }
    for (const kind of new Set(links.map(link => link.kind))) {
      expect(kind).toMatch(/^[A-Z_]+$/);
      await tx.run(`UNWIND $rows AS row
        MATCH (a:FormDBStudy {id:row.source, scope:$scope}), (b:FormDBStudy {id:row.target, scope:$scope})
        CREATE (a)-[r:${kind}]->(b) SET r = row`,
        { rows: links.filter(link => link.kind === kind), scope });
    }
    for (const program of paths) {
      const gql = notation(program);
      const scoped = gql.replace(/^MATCH \(s(:FormShape)?\)/, 'MATCH (s$1:FormDBStudy {scope:$scope})');
      expect(scoped).not.toBe(gql);
      const neo = await tx.run(scoped, { scope });
      const result = await agent.collections.baseframe.collect({ user: { username: 'tester' }, databaseId: 'formdb', program });
      if (!result.ok) throw new Error(JSON.stringify(result.error));
      const rows = neo.records.map(record => record.toObject());
      expect(rows).toHaveLength(result.output.table.rows.length);
      expect(rows).toEqual(expect.arrayContaining(result.output.table.rows));
    }
  } finally {
    try { await tx.rollback(); }
    finally { await session.close(); await defaultConnection.close(); }
  }
}, 30000);

it('extends the same Logic repository without weakening its six Pillar checks', () => {
  const plain = new FormDB(pillars);
  expect(new ModelFormDB(plain.toJSON()).graph()).toEqual(plain.graph());
  expect(plain.program('supplier.contact').sdsl).toBeUndefined();
  expect(() => new FormDB(example)).toThrow(/declaration schema/);
  expect(() => new ModelFormDB({ ...example, morphs: [] })).toThrow(/Unresolved/);
  expect(() => new ModelFormDB({ ...example, sdsl: [{ ...declaration, models: [] }] })).toThrow(/Model/);
});

it('resolves the governing SDSL and preserves its Models, Features and Plans across a snapshot', async () => {
  const db = new ModelFormDB(example);
  const spec = db.givenForm('supplier.contact')!.sdsl!;
  expect(spec).toMatchObject(declaration);
  const restored = new ModelFormDB(JSON.parse(JSON.stringify(db)));
  expect(await restored.getSpecificationById(spec.id)).toEqual(spec);
  expect(restored.graph()).toEqual(db.graph());
  expect(restored.program('supplier.contact')).toMatchObject({
    gdsl: { attributes: { 'form.logic': spec.id } },
    sdsl: [{ name: spec.id, attributes: spec.classification }],
    applicationForms: [{ features: ['supplier.name', 'supplier.email', 'supplier.address'] }],
  });
  const before = db.baseFrame();
  await expect(db.deleteSpecification(spec.id)).rejects.toThrow(/Unresolved/);
  await expect(db.saveSpecification({ ...spec, features: [...spec.features, spec.features[0]] })).rejects.toThrow(/Duplicate/);
  await expect(db.saveSpecification({ ...spec, models: [] })).rejects.toThrow(/Model/);
  expect(db.formDBRevision).toBe(0);
  expect(db.baseFrame()).toEqual(before);
  await db.saveSpecification({ ...spec, title: 'Vendors' });
  expect(db.baseFrame().nodes.find(c => c.name === 'name')?.values).toContain('Vendors');
  expect(before.nodes.find(c => c.name === 'name')?.values).not.toContain('Vendors');
});

it('scopes Feature ids to each Model and leaves unselected SDSL out of the Program', async () => {
  const db = new ModelFormDB(example);
  const { sdsl, ...unbound } = example.givenForms[0];
  await db.saveGivenForm(unbound);
  await db.saveSpecification({
    ...example.sdsl[0], models: [...example.sdsl[0].models, { id: 'buyer', label: 'Buyer' }],
    features: [...example.sdsl[0].features, { ...example.sdsl[0].features[0], modelId: 'buyer' }],
  });
  const links = db.graph().links.filter(link => link.kind === 'HAS_FEATURE');
  expect(new Set(links.map(l => l.target)).size).toBe(4);
  expect(db.program(unbound.id).sdsl).toBeUndefined();
  expect(db.program(unbound.id).gdsl?.attributes).toBeUndefined();
  await expect(db.deleteSpecification(sdsl!)).resolves.toBe(true);
  await expect(db.saveGivenForm(example.givenForms[0])).rejects.toThrow(/Unresolved/);
});

it('keeps Shape fields independent of the selected SDSL Features', async () => {
  const db = new ModelFormDB(example);
  const { given, sdsl, form } = db.givenForm('supplier.contact')!;
  const before = db.program(given.id);
  await db.saveSpecification({
    ...sdsl!, requiresModelData: false, plans: [],
    features: [{ id: 'dispatch', modelId: 'supplier', label: 'Dispatch contact' }],
  });
  expect(db.givenForm(given.id)?.form).toEqual(form);
  expect(db.program(given.id).shape).toEqual(before.shape);
  expect(db.program(given.id).applicationForms?.[0].features).toEqual(['supplier.dispatch']);
  const selection = db.graph().links.filter(link => link.kind === 'HAS_SDSL');
  expect(selection).toEqual([expect.objectContaining({ source: 'FormShape/supplier', givenForm: given.id })]);
  const graph = db.graph();
  const model = graph.nodes.find(node => node.type === 'sdsl.ModelSpec');
  expect(graph.links.filter(link => link.kind === 'HAS_FEATURE')).toEqual([expect.objectContaining({ source: model?.id })]);
});
