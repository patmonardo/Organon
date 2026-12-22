import { PrismaPg } from '@prisma/adapter-pg';
import { PrismaClient } from '../generated/prisma/client';
import { suppliers } from '../suppliers';

async function seed() {
  const connectionString = process.env.DATABASE_URL;
  if (!connectionString) throw new Error('Set DATABASE_URL to seed Studio.');
  const db = new PrismaClient({ adapter: new PrismaPg({ connectionString }) });
  try {
    await db.supplier.createMany({ data: suppliers.store.initial, skipDuplicates: true });
  } finally {
    await db.$disconnect();
  }
}

seed().catch(error => {
  console.error(error);
  process.exitCode = 1;
});
