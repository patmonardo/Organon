import { expect, it, vi } from 'vitest';
import { execFileSync } from 'node:child_process';
import { FormDB, formCall, GdsTsjsonResponseSchema } from '@organon/logic';
import { existsSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { studioApi } from '../examples/studio/app/server/plugin-api';
import { fields, openSdsl, readSdsl, specificationFields } from '../examples/studio/app/data/logic/sdsl';
import { dataModel, species, formDBPairs, formDBProgram, formDBQueries, formDBStudy, inspectPillar } from '../examples/studio/app/data/baseframe/formdb';
import { createAgentApi } from '../src/sdsl/agent.generated';
import { RecordedFormSchema } from '../src/sdsl/form-reflection';
import { parseGql } from '../src/sdsl/baseframe';
import { componentSources } from '../src/generator/application/idea';
import { modelDataFor, RecordSpecSchema, recordShape } from '../src/sdsl/record';
import { inspectFormPillar, ModelFormDB } from '../src/sdsl/formdb';
import { supplierRepository } from '../examples/studio/supplier-form';
import declaration from '../examples/studio/suppliers.sdsl.json';
import pillars from '../../logic/examples/formdb.json';
import { suppliers } from '../examples/studio/suppliers';

const example = supplierRepository.toJSON();
const views = Object.keys(formDBQueries) as (keyof typeof formDBQueries)[];
const cli = resolve('../target/debug/tsjson_cli');

it('edits the SDSL for a detached GivenForm and projects the same change into Model and BaseFrame', () => {
  expect(fields(specificationFields).map(f => f.key)).toEqual(expect.arrayContaining(['models', 'features', 'plans']));
  const draft = structuredClone(species);
  draft.id = 'sandbox.suppliers';
  Object.assign(draft.features[1], { label: 'Dispatch email', maxLength: 180 });
  const study = openSdsl(draft);
  expect(study.repository.givenForm('supplier.contact')?.sdsl).toEqual(study.spec);
  expect(study.program.gdsl?.attributes?.['form.logic']).toBe(draft.id);
  expect(study.schema).toContain('email String @unique @db.VarChar(180)');
  expect(formDBStudy('species', study).expected).toContainEqual(expect.objectContaining({ feature: 'Dispatch email' }));
  expect(study.program.applicationForms?.[0].specifications).toEqual(formDBProgram.applicationForms?.[0].specifications);
  expect(species.features[1].maxLength).toBe(254);
  expect(formDBProgram.gdsl?.attributes?.['form.logic']).toBe('studio.suppliers');
});

it('reports SDSL validation separately from a Model Data diagnostic and preserves arbitrary metadata', () => {
  const draft = structuredClone(species);
  draft.features[1].modelId = 'missing';
  expect(readSdsl(draft).error).toContain('Unknown SDSL Feature Model');
  draft.features[1].modelId = 'supplier';
  draft.features[1].datatype = 'integer';
  expect(openSdsl(draft).modelError).toContain('Only string Features');
  expect(openSdsl({ ...draft, requiresModelData: false })).toMatchObject({ modelError: undefined, schema: undefined });
  expect(readSdsl({ ...species, typo: true }).error).toContain('typo');
  expect(openSdsl({ ...species, meta: { custom: true } }).spec.meta).toEqual({ custom: true });
});

it('inspects the requested GivenForm by identity in a multi-application Program', () => {
  const source = supplierRepository.givenForm('supplier.contact')!;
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
  for (const { principleStage, lawStage } of formDBPairs) {
    const principle = inspectPillar(principleStage);
    const effect = inspectPillar(lawStage);
    expect(principle.counterpart).toBe(lawStage);
    expect(effect.counterpart).toBe(principleStage);
    for (const reading of [principle, effect]) {
      const excerpt = JSON.parse(reading.projection);
      expect(formDBProgram).toMatchObject(excerpt);
      expect(excerpt.applicationForms[0].specifications[reading.key]).toBe(JSON.parse(reading.record).id);
    }
  }
});

it.skipIf(!existsSync(cli))('prepares the GivenForm in the Rust Form Server', () => {
  const request = formCall('preview', {
    user: { username: 'studio' }, databaseId: 'formdb', program: formDBProgram,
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
  const agent = createAgentApi({
    name: 'tsjson_cli', mode: 'live',
    async run({ input }) {
      const reply = execFileSync(cli, [], { input: JSON.stringify(input), encoding: 'utf8' });
      const result = GdsTsjsonResponseSchema.parse(JSON.parse(reply));
      return result.ok ? { ok: true, output: result.data } : { ok: false, error: result.error };
    },
  });
  const result = await agent.form.evaluate({
    user: { username: 'studio' }, databaseId: 'formdb', graphName: 'orders', program: formDBProgram,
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
      user: { username: 'studio' }, databaseId: 'formdb', program: structuredClone(formDBProgram),
    });
    const specs = request.program.applicationForms![0].specifications!;
    if (value === undefined) delete specs['effect.property'];
    else specs['effect.property'] = value;
    const result = execFileSync(cli, [], { input: JSON.stringify(request), encoding: 'utf8' });
    expect(JSON.parse(result)).toMatchObject({ ok: false, error: { message: expect.stringContaining('effect.property') } });
  }
});

it.skipIf(!existsSync(cli))('checks every FormDB study against Rust BaseFrame paths', async () => {
  vi.stubEnv('ORGANON_TSJSON_CLI', cli);
  vi.stubEnv('ORGANON_APP_TOKEN', '');
  try {
    const api = studioApi({ host: 'localhost' });
    for (const view of views) {
      const study = formDBStudy(view);
      const result = await api.baseframe.collect(study.program);
      if (!result.ok) throw new Error(JSON.stringify(result.error));
      study.verifyResult(result.output);
      expect(result.output.bindings).toHaveLength(study.expected.length);
    }
  } finally { vi.unstubAllEnvs(); }
}, 30000);

it('generates the installed Supplier Model and Prisma schema from the FormDB Species', () => {
  const files = componentSources({ id: 'studio', name: 'Studio', components: [suppliers] }, { runtime: true });
  expect(files['prisma/schema.prisma']).toBe(dataModel);
  for (const path of ['prisma/schema.prisma', 'app/model/suppliers.ts']) {
    const installed = readFileSync(resolve('examples/studio', path), 'utf8');
    expect(files[path]).toBe(installed.slice(installed.indexOf('\n') + 1));
  }
  expect(dataModel).toContain('email String @unique @db.VarChar(254)');
  expect(dataModel).not.toContain('search');
  const withAnalysis = modelDataFor({ ...species, plans: [{ id: 'fit', modelId: 'supplier', label: 'Fit' }] });
  expect(withAnalysis?.repository.plans).toEqual([]);
  expect(withAnalysis?.declaration.plans?.[0].id).toBe('fit');
  expect(modelDataFor({ ...species, requiresModelData: false })).toBeUndefined();
  expect(modelDataFor({ ...species, requiresModelData: undefined })).toBeUndefined();
});

it('keeps the sample Shape in sync with the Studio Supplier field declaration', () => {
  const { fields } = recordShape(RecordSpecSchema.parse(suppliers.record));
  const study = formDBStudy('fields');
  expect(study.expected).toEqual(fields.map(f => ({
    form: 'Supplier', field: f.id, required: f.required, maximum: f.validation?.maxLength,
  })));
});

it('walks all six Pillars in a single GivenForm and checks all three correspondences', () => {
  for (const view of views) {
    const study = formDBStudy(view);
    expect(parseGql(study.gql, study.program)).toEqual(study.program);
    expect(() => study.verifyResult({ table: { rows: [] } })).toThrow(/FormDB/);
  }
  const { path } = formDBStudy('pillars').program;
  expect([path.start.label, ...path.links.map(h => h.target.label)])
    .toEqual(['FormShape', 'Context', 'Morph', 'Aspect', 'Property', 'Entity']);
  expect(formDBStudy('correspondence').expected).toHaveLength(3);
});

// Opt in explicitly. Only the supplied fixture is staged. No seed, reset or
// commit is involved, and matches cannot escape this transaction's namespace.
it.skipIf(process.env.ORGANON_FORMDB_NEO4J !== '1')('compares Neo4j Cypher with the Rust BaseFrame results', async () => {
  const { defaultConnection } = await import('../../logic/src/repository/neo4j-client');
  const { nodes, links } = new ModelFormDB(example).graph();
  const scope = crypto.randomUUID();
  const session = defaultConnection.getSession();
  const tx = session.beginTransaction({ timeout: 20000 });
  vi.stubEnv('ORGANON_TSJSON_CLI', cli);
  vi.stubEnv('ORGANON_APP_TOKEN', '');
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
    const api = studioApi({ host: 'localhost' });
    for (const view of views) {
      const study = formDBStudy(view);
      const scoped = study.gql.replace(/^MATCH \(s(:FormShape)?\)/, 'MATCH (s$1:FormDBStudy {scope:$scope})');
      expect(scoped).not.toBe(study.gql);
      const neo = await tx.run(scoped, { scope });
      const result = await api.baseframe.collect(study.program);
      if (!result.ok) throw new Error(JSON.stringify(result.error));
      study.verifyResult(result.output);
      const rows = neo.records.map(record => record.toObject());
      expect(rows).toHaveLength(result.output.table.rows.length);
      expect(rows).toEqual(expect.arrayContaining(result.output.table.rows));
    }
  } finally {
    vi.unstubAllEnvs();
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
