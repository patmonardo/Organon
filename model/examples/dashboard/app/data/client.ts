import { PrismaPg } from '@prisma/adapter-pg';
import { PrismaClient } from '../../generated/prisma/client';

const cache = globalThis as typeof globalThis & { dashboardPrisma?: PrismaClient };

// Next may load modules during a build. Require the database only on first use.
export function getPrisma(): PrismaClient {
  if (cache.dashboardPrisma) return cache.dashboardPrisma;
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new Error('Set DATABASE_URL or run the dashboard demo.');
  const adapter = new PrismaPg({ connectionString });
  cache.dashboardPrisma = new PrismaClient({ adapter });
  return cache.dashboardPrisma;
}
