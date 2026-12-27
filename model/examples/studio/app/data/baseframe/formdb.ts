import { inspectFormPillar, type FormPillar } from '@sdk/sdsl/formdb';
import { notation, parseGql, type Result } from '@sdk/sdsl/baseframe';
import { supplierForm } from '../../../supplier-form';
import { original } from '../logic/sdsl';
export { dataModel, species, formDBProgram } from '../logic/sdsl';

// Compare Kernel rows with the declaration independently of the Node and Link projection.
const { given, form, context, morph, entity, property, aspect } = supplierForm;
const names = {
  form: form.name, context: context.name ?? context.id, morph: morph.name ?? morph.id,
  entity: entity.name ?? entity.id, property: property.name ?? property.id, aspect: aspect.name ?? aspect.id,
};

export const formDBQueries = {
  pillars: 'Six Pillars',
  correspondence: 'Correspondences',
  fields: 'Form fields',
  species: 'SDSL',
};

export function formDBStudy(view: keyof typeof formDBQueries, { spec, repository } = original) {
  const graph = repository.baseFrame();
  const { text, expected, title } = {
    pillars: {
      title: 'One path through the six Pillars',
      text: `MATCH (s:FormShape)-[a:PRINCIPLE]->(c:Context)-[b:PRINCIPLE]->(m:Morph)
        -[r:CORRESPONDS_TO]->(x:Aspect)<-[d:LAW]-(p:Property)<-[e:LAW]-(n:Entity)
        WHERE a.givenForm = b.givenForm AND b.givenForm = r.givenForm
          AND r.givenForm = d.givenForm AND d.givenForm = e.givenForm
        RETURN s.name AS form, c.name AS context, m.name AS morph,
          n.name AS entity, p.name AS property, x.name AS aspect`,
      expected: [names],
    },
    correspondence: {
      title: 'How Principle and Law correspond',
      text: `MATCH (s)-[r:CORRESPONDS_TO]->(t)
        RETURN s.name AS principle, t.name AS effect, r.reason AS reason`,
      expected: given.correspondences.map(c => ({
        principle: names[c.principleStage], effect: names[c.lawStage], reason: c.principle,
      })),
    },
    species: {
      title: 'From Shape to SDSL Features',
      text: `MATCH (s:FormShape)-[r:HAS_SDSL]->(d:Entity)-[m:HAS_MODEL]->(p:Property)-[f:HAS_FEATURE]->(x:Property)
        RETURN d.name AS specification, p.name AS model, x.name AS feature, x.required AS required`,
      expected: spec.features.filter(f => f.modelId).map(f => ({
        specification: spec.title, model: spec.models.find(m => m.id === f.modelId)!.label,
        feature: f.label, required: f.required ?? null,
      })),
    },
    fields: {
      title: 'Fields of the Supplier Shape',
      text: `MATCH (s:FormShape)-[r:HAS_FIELD]->(f:FormField)
        RETURN s.name AS form, f.key AS field, f.required AS required, f.maxLength AS maximum`,
      expected: form.fields.map(f => ({
        form: form.name, field: f.id, required: f.required ?? false, maximum: f.validation?.maxLength ?? null,
      })),
    },
  }[view];
  const program = parseGql(text, graph);
  const rows = (records: Result['table']['rows']) => records.map(row =>
    JSON.stringify(program.returns.map(p => row[p.alias]))).sort();
  function verifyResult({ table }: { table: Pick<Result['table'], 'rows'> }) {
    const actual = rows(table.rows);
    if (actual.length !== expected.length || rows(expected).some((row, i) => row !== actual[i])) {
      throw new Error('Kernel rows differ from the FormDB declaration.');
    }
  }
  return { title, program, gql: notation(program), expected, verifyResult };
}

// Two views of the same declaration. Keep timestamps supplied by schema
// defaults out of the browser's reading of the authored example.
export type Pillar = FormPillar;
const titles = {
  form: 'Shape', context: 'Context', morph: 'Morph',
  entity: 'Entity', property: 'Property', aspect: 'Aspect',
};
export const formDBPairs = given.correspondences;
export function pillarLabel(stage: Pillar) {
  return { title: titles[stage], name: names[stage] };
}
export function inspectPillar(stage: Pillar, formDBProgram = original.program) {
  const { record, projection, ...reading } = inspectFormPillar(supplierForm, formDBProgram, stage);
  return {
    ...pillarLabel(stage), ...reading,
    record: JSON.stringify(record, (k, v) => k === 'createdAt' || k === 'updatedAt' ? undefined : v, 2),
    projection: JSON.stringify(projection, null, 2),
  };
}
