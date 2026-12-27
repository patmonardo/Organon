import type { Neo4jConnection } from './neo4j-client';
import { PillarRecords } from './records';
import { PropertyShapeSchema, type PropertyShapeRepo } from '../schema/property';

/**
 * PropertyShapeRepository
 *
 * Manages the persistence of Property Shapes in Neo4j.
 * Properties represent Law/Invariant as Middle Terms mediating Entity ↔ Aspect.
 * Based on Ground, Condition, Facticity, Entity - the conditional genesis of ground:conditions.
 */
export class PropertyShapeRepository {
  private readonly records: PillarRecords<typeof PropertyShapeSchema>;

  constructor(connection: Neo4jConnection) {
    this.records = new PillarRecords(connection, 'Property', PropertyShapeSchema);
  }

  saveProperty(data: Partial<PropertyShapeRepo>): Promise<PropertyShapeRepo> {
    return this.records.save(data);
  }

  getPropertyById(id: string): Promise<PropertyShapeRepo | null> {
    return this.records.get(id);
  }

  findProperties(criteria: {
    type?: string;
    tags?: string[];
  } = {}): Promise<PropertyShapeRepo[]> {
    return this.records.find(criteria);
  }

  deleteProperty(id: string): Promise<boolean> {
    return this.records.remove(id);
  }
}
