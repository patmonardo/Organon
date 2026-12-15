import type { z } from 'zod';
import type { RecordListRequest } from '@organon/model/sdsl/record-plan';
import type { OperationResult } from '@data/schema/base';
import { Prisma, type Contact } from '../../generated/prisma/client';
import { getPrisma } from '@data/client';
import type { contact } from '@data/schema/contact';

export class ContactModel {
  static async list({ search, orderBy, offset, pageSize }: RecordListRequest) {
    const where: Prisma.ContactWhereInput = search ? {
      OR: search.featureIds.map(id => ({
        [id]: { contains: search.term, mode: 'insensitive' },
      })),
    } : {};
    const prisma = getPrisma();
    const [rows, count] = await prisma.$transaction([
      prisma.contact.findMany({
        where, orderBy: [{ [orderBy.featureId]: orderBy.direction }, { id: 'asc' }],
        skip: offset, take: pageSize,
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
