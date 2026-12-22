import { RecordRepositorySchema, type RecordRepositorySpec, type RecordSpec } from '../sdsl/record-model';

type Feature = RecordRepositorySpec['features'][number];
const scalar = {
  string: 'String', integer: 'Int', float: 'Float', boolean: 'Boolean',
  datetime: 'DateTime', json: 'Json',
} satisfies Record<Feature['datatype'], string>;

const identity = {
  uuid: 'String @id @default(uuid())',
  assigned: 'String @id',
  increment: 'Int @id @default(autoincrement())',
};

// Labels can be localized. Only validated ids contribute to Prisma identifiers.
function modelName(id: string) {
  return id[0].toUpperCase() + id.slice(1);
}

function column(feature: Feature) {
  const { id, datatype, required, unique, maxLength } = feature;
  const type = scalar[datatype] + (required ? '' : '?');
  return [id, type, unique && '@unique', maxLength && `@db.VarChar(${maxLength})`]
    .filter(Boolean).join(' ');
}

// Generate a single PostgreSQL schema for the entire Repository. A relation
// is declared once on its foreign key, including the name of its inverse.
export function prismaSchema(input: unknown): string {
  const { models, features } = RecordRepositorySchema.parse(input);
  const fields = new Map<string, string[]>();
  for (const model of models) {
    const name = modelName(model.id);
    if (/^(String|Int|Float|Boolean|DateTime|Json|Decimal|Bytes|BigInt|PrismaClient)$/.test(name)
      || model.id in Object.prototype) {
      throw new Error(`Reserved Prisma model name: ${name}`);
    }
    fields.set(model.id, [`id ${identity[model.identity]}`]);
  }
  for (const feature of features) {
    fields.get(feature.modelId)!.push(column(feature));
  }
  for (const { id, modelId, references, required, unique } of features) {
    if (!references) continue;
    const { modelId: target, field, inverse } = references;
    const relation = JSON.stringify(modelId + '.' + id);
    fields.get(modelId)!.push(
      `${field} ${modelName(target)}${required ? '' : '?'} @relation(${relation}, fields: [${id}], references: [id])`,
    );
    fields.get(target)!.push(`${inverse} ${modelName(modelId)}${unique ? '?' : '[]'} @relation(${relation})`);
  }

  const declarations = Array.from(fields, ([id, lines]) =>
    `model ${modelName(id)} {\n  ${lines.join('\n  ')}\n}`);
  return `generator client {
  provider = "prisma-client"
  output   = "../generated/prisma"
}

datasource db {
  provider = "postgresql"
}

${declarations.join('\n\n')}
`;
}

// The generated Model keeps the actual Prisma delegate and its typed inputs.
// Only the Form boundary converts optional database values to empty strings.
export function prismaRecordModel(record: RecordSpec, form: string, runtime: boolean) {
  const spec = RecordRepositorySchema.parse(record);
  const id = spec.models[0].id;
  const name = modelName(id);
  const unique = spec.features.filter(f => f.unique).map(f => f.id);
  const fields = spec.features.map(f => `    ${f.id}: row.${f.id}${f.required ? '' : " ?? ''"},`).join('\n');
  const data = spec.features.map(f => `      ${f.id}: values.${f.id}${f.required ? '' : ' || null'},`).join('\n');
  return `import { PrismaPg } from '@prisma/adapter-pg';
import { Prisma, PrismaClient, type ${name} as RecordData } from '../../generated/prisma/client';
import type { BusinessForm } from '${runtime ? '../runtime/sdsl' : '@sdk/sdsl/idea'}';
import { RepositoryModel, RecordConflict, type RecordListRequest } from '${runtime ? '../runtime/data' : '@sdk/data/record-repository'}';

export const form = ${form} satisfies BusinessForm;

const cache = globalThis as typeof globalThis & { recordRepository?: PrismaClient };

export function repository(): PrismaClient {
  if (cache.recordRepository) return cache.recordRepository;
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new Error('Set DATABASE_URL to open the Record Repository.');
  cache.recordRepository = new PrismaClient({ adapter: new PrismaPg({ connectionString }) });
  return cache.recordRepository;
}

function editorRow(row: RecordData) {
  return {
    id: row.id,
${fields}
  };
}

export class ${name}Model extends RepositoryModel {
  async list({ search, orderBy, offset, pageSize }: RecordListRequest) {
    const where: Prisma.${name}WhereInput = search ? {
      OR: search.featureIds.map(id => ({ [id]: { contains: search.term, mode: 'insensitive' } })),
    } : {};
    return repository().$transaction(async tx => {
      const count = await tx.${id}.count({ where });
      const totalPages = Math.max(1, Math.ceil(count / pageSize));
      const rows = await tx.${id}.findMany({
        where, orderBy: [{ [orderBy.featureId]: orderBy.direction }, { id: 'asc' }],
        skip: Math.min(offset, (totalPages - 1) * pageSize), take: pageSize,
      });
      return { rows: rows.map(editorRow), count, totalPages };
    }, { isolationLevel: 'RepeatableRead' });
  }

  async find(id: string) {
    const row = await repository().${id}.findUnique({ where: { id } });
    return row && editorRow(row);
  }

  protected async write(id: string | null, values: Record<string, string>) {
    const data = {
${data}
    };
    try {
      const records = repository().${id};
      return id === null ? await records.create({ data }) : await records.update({ where: { id }, data });
    } catch (error) {
      if (error instanceof Prisma.PrismaClientKnownRequestError) {
        if (error.code === 'P2025') throw new RecordConflict('This record no longer exists.');
        if (error.code === 'P2002') {
          const unique: string[] = ${JSON.stringify(unique)};
          const target = error.meta?.target;
          const field = unique.length === 1 ? unique[0] : unique.find(f => Array.isArray(target) && target.includes(f));
          throw new RecordConflict('A unique value is already in use.', field);
        }
      }
      throw error;
    }
  }

  async remove(id: string) {
    const result = await repository().${id}.deleteMany({ where: { id } });
    return result.count === 1;
  }
}

export const model = new ${name}Model(form.record);
`;
}
