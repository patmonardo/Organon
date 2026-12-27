import { formDBProgram, resolveGivenForm, FormDBSchema, type FormDBGivenForm,
  type FormDBProgramBinding, type ResolvedGivenForm, type FormDBSnapshot } from '../schema/formdb';
import { baseFrameSource, formDBGraph, type FormDBGraph, type FormDBGraphProjection } from './formdb-graph';
import { representation } from './representation';

type Table = keyof FormDBSnapshot;
type Row<K extends Table> = FormDBSnapshot[K][number];

type Projection<S extends { id: string }> = {
  schema: { parse(input: unknown): FormDBSnapshot<S> };
  graph: FormDBGraphProjection<S>;
  program(spec: S): FormDBProgramBinding;
};

/** A local FormDB for the six Form Engines. A revision replaces its records
 * and logical graph together. Sync to BaseFrame is explicit and read-only. */
export class FormDB<S extends { id: string } = never> {
  private records: FormDBSnapshot<S>;
  private source: FormDBGraph;
  private columns?: ReturnType<typeof baseFrameSource>;
  private readonly positions = new Map<Table, Map<string, number>>();
  private revision = 0;

  // Local to this repository instance. Never use it as a persisted identity.
  get formDBRevision() { return this.revision; }

  constructor(input: unknown = {}, private readonly projection?: Projection<S>) {
    this.records = this.snapshot(input);
    this.source = formDBGraph(this.records, projection?.graph);
  }

  private snapshot(input: unknown): FormDBSnapshot<S> {
    return (this.projection?.schema ?? FormDBSchema).parse(representation(input));
  }

  toJSON(): FormDBSnapshot<S> { return structuredClone(this.records); }

  graph(): FormDBGraph { return structuredClone(this.source); }

  baseFrame() {
    this.columns ??= baseFrameSource(this.source);
    return structuredClone(this.columns);
  }

  // Read all six records together, without mixing revisions across awaits.
  givenForm(id: string): ResolvedGivenForm<S> | null {
    const given = this.records.givenForms.find(row => row.id === id);
    if (!given) return null;
    return structuredClone(resolveGivenForm(this.records, given));
  }

  program(id: string) {
    const source = this.givenForm(id);
    if (!source) throw new Error('Unknown FormDB GivenForm ' + id);
    return formDBProgram(source, source.sdsl && this.projection?.program(source.sdsl));
  }

  protected async get<K extends Table>(table: K, id: string): Promise<FormDBSnapshot<S>[K][number] | null> {
    let index = this.positions.get(table);
    if (!index) {
      index = new Map(this.records[table].map((row, i) => [row.id, i]));
      this.positions.set(table, index);
    }
    const position = index.get(id);
    return position === undefined ? null : structuredClone(this.records[table][position]);
  }

  private replace(table: Table, rows: unknown[]) {
    const next = this.snapshot({ ...this.records, [table]: rows });
    this.source = formDBGraph(next, this.projection?.graph);
    this.records = next;
    this.positions.delete(table);
    this.columns = undefined;
    this.revision++;
  }

  protected async save<K extends Table>(table: K, data: { id?: string }): Promise<FormDBSnapshot<S>[K][number]> {
    const rows = this.records[table];
    const index = rows.findIndex(row => row.id === data.id);
    const position = index < 0 ? rows.length : index;
    this.replace(table, [...rows.slice(0, position), data, ...rows.slice(position + 1)]);
    return structuredClone(this.records[table][position]);
  }

  protected async remove(table: Table, id: string) {
    const kept = this.records[table].filter(row => row.id !== id);
    if (kept.length === this.records[table].length) return false;
    this.replace(table, kept);
    return true;
  }

  getGivenFormById(id: string): Promise<Row<'givenForms'> | null> { return this.get('givenForms', id); }
  saveGivenForm(givenForm: FormDBGivenForm): Promise<Row<'givenForms'>> { return this.save('givenForms', givenForm); }
  deleteGivenForm(id: string) { return this.remove('givenForms', id); }

  getFormById(id: string): Promise<Row<'forms'> | null> { return this.get('forms', id); }
  saveForm(form: Row<'forms'>): Promise<Row<'forms'>> { return this.save('forms', form); }
  deleteForm(id: string) { return this.remove('forms', id); }

  getContextById(id: string): Promise<Row<'contexts'> | null> { return this.get('contexts', id); }
  saveContext(context: Partial<Row<'contexts'>>): Promise<Row<'contexts'>> { return this.save('contexts', context); }
  deleteContext(id: string) { return this.remove('contexts', id); }

  getMorphById(id: string): Promise<Row<'morphs'> | null> { return this.get('morphs', id); }
  saveMorph(morph: Partial<Row<'morphs'>>): Promise<Row<'morphs'>> { return this.save('morphs', morph); }
  deleteMorph(id: string) { return this.remove('morphs', id); }

  getEntityById(id: string): Promise<Row<'entities'> | null> { return this.get('entities', id); }
  saveEntity(entity: Partial<Row<'entities'>>): Promise<Row<'entities'>> { return this.save('entities', entity); }
  deleteEntity(id: string) { return this.remove('entities', id); }

  getPropertyById(id: string): Promise<Row<'properties'> | null> { return this.get('properties', id); }
  saveProperty(property: Partial<Row<'properties'>>): Promise<Row<'properties'>> { return this.save('properties', property); }
  deleteProperty(id: string) { return this.remove('properties', id); }

  getAspectById(id: string): Promise<Row<'aspects'> | null> { return this.get('aspects', id); }
  saveAspect(aspect: Partial<Row<'aspects'>>): Promise<Row<'aspects'>> { return this.save('aspects', aspect); }
  deleteAspect(id: string) { return this.remove('aspects', id); }
}
