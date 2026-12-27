import type { Neo4jConnection } from './neo4j-client';
import { PillarRecords } from './records';
import type { EntityShapeRepo } from '../schema/entity';
import { FormDBEntitySchema } from '../schema/formdb';

/**
 * EntityShapeRepository
 *
 * Stores the Form reference and particulars. Model owns empirical values.
 */
export class EntityShapeRepository {
  private readonly records: PillarRecords<typeof FormDBEntitySchema>;

  constructor(connection: Neo4jConnection) {
    this.records = new PillarRecords(connection, 'Entity', FormDBEntitySchema);
  }

  saveEntity(data: Partial<EntityShapeRepo>): Promise<EntityShapeRepo> {
    return this.records.save({ ...data, type: data.type ?? 'entity.unknown' });
  }

  getEntityById(id: string): Promise<EntityShapeRepo | null> {
    return this.records.get(id);
  }

  findEntities(criteria: {
    type?: string;
    tags?: string[];
  } = {}): Promise<EntityShapeRepo[]> {
    return this.records.find(criteria);
  }

  deleteEntity(id: string): Promise<boolean> {
    return this.records.remove(id);
  }
}
