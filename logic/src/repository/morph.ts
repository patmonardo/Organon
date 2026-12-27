import type { Neo4jConnection } from './neo4j-client';
import { PillarRecords } from './records';
import { MorphShapeSchema, type MorphShapeRepo } from '../schema/morph';

/**
 * MorphRepository
 *
 * Manages the persistence of Morph Shapes in Neo4j.
 * Morphs represent the Ground (Grund) - the unity of Shape and Context.
 */
export class MorphRepository {
  private readonly records: PillarRecords<typeof MorphShapeSchema>;

  constructor(connection: Neo4jConnection) {
    this.records = new PillarRecords(connection, 'Morph', MorphShapeSchema);
  }

  saveMorph(data: Partial<MorphShapeRepo>): Promise<MorphShapeRepo> {
    return this.records.save(data);
  }

  getMorphById(id: string): Promise<MorphShapeRepo | null> {
    return this.records.get(id);
  }

  findMorphs(criteria: {
    type?: string;
    inputType?: string;
    outputType?: string;
  } = {}): Promise<MorphShapeRepo[]> {
    return this.records.find(criteria);
  }

  deleteMorph(id: string): Promise<boolean> {
    return this.records.remove(id);
  }
}
