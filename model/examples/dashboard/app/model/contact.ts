import type { z } from 'zod';
import type { OperationResult } from '@data/schema/base';
import { Prisma, type Contact } from '../../generated/prisma/client';
import { getPrisma } from '@data/client';
import { contact } from '@data/schema/contact';

const pageSize = 10;

export class ContactModel {
  static async list(query: string, page: number) {
    const where: Prisma.ContactWhereInput = query ? {
      OR: contact.specification.features.map(({ id }) => ({
        [id]: { contains: query, mode: 'insensitive' },
      })),
    } : {};
    const prisma = getPrisma();
    const [rows, count] = await prisma.$transaction([
      prisma.contact.findMany({
        where, orderBy: [{ name: 'asc' }, { id: 'asc' }],
        skip: (page - 1) * pageSize, take: pageSize,
      }),
      prisma.contact.count({ where }),
    ], { isolationLevel: "RepeatableRead" });
    return { rows, totalPages: Math.ceil(count / pageSize) };
  }

  static find(id: string) {
    return getPrisma().contact.findUnique({ where: { id } });
  }

  static async save(id: string | null, data: z.output<typeof contact.values>): Promise<OperationResult<Contact>> {
    try {
      const prisma = getPrisma();
      const row = id === null
        ? await prisma.contact.create({ data })
        : await prisma.contact.update({ where: { id }, data });
      return { status: 'success', data: row, message: 'Contact saved.' };
    } catch (error) {
      if (error instanceof Prisma.PrismaClientKnownRequestError) {
        if (error.code === 'P2002') {
          const message = 'A contact already uses this email.';
          return { status: 'error', data: null, message, errors: { email: [message] } };
        }
        if (error.code === 'P2025') {
          return { status: 'error', data: null, message: 'This contact no longer exists.' };
        }
      }
      return { status: 'error', data: null, message: 'Could not save this contact. Please try again.' };
    }
  }

  static remove(id: string) {
    return getPrisma().contact.deleteMany({ where: { id } });
  }
}
