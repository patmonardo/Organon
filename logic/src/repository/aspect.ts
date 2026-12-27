import type { Neo4jConnection } from './neo4j-client';
import { PillarRecords } from './records';
import { AspectShapeSchema, type AspectShapeRepo } from '../schema/aspect';

/**
 * AspectShapeRepository
 *
 * Manages the persistence of Aspect Shapes in Neo4j.
 * Aspects represent spectral/relational perspectives - how essences appear in existence.
 */
export class AspectShapeRepository {
  private readonly records: PillarRecords<typeof AspectShapeSchema>;

  constructor(connection: Neo4jConnection) {
    this.records = new PillarRecords(connection, 'Aspect', AspectShapeSchema);
  }

  saveAspect(data: Partial<AspectShapeRepo>): Promise<AspectShapeRepo> {
    return this.records.save(data);
  }

  getAspectById(id: string): Promise<AspectShapeRepo | null> {
    return this.records.get(id);
  }

  findAspects(criteria: {
    type?: string;
    tags?: string[];
  } = {}): Promise<AspectShapeRepo[]> {
    return this.records.find(criteria);
  }

  deleteAspect(id: string): Promise<boolean> {
    return this.records.remove(id);
  }
}
