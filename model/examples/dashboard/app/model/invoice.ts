import { getPrisma } from "@data/client";
import type { OperationResult } from "@/data/schema/base";
import {
  InvoiceShapeSchema,
  InvoiceStatusSchema,
  parseAmountInCents,
  CreateInvoiceSchema,
  UpdateInvoiceSchema,
} from "@/data/schema/invoice";
import type {
  Invoice,
  InvoiceShape,
  CreateInvoice,
  UpdateInvoice,
  InvoiceWithCustomer,
  InvoiceStatus,
} from "@/data/schema/invoice";
import { BaseModel } from "./base";

function invoiceFilter(query: string) {
  if (!query) return {};
  const status = InvoiceStatusSchema.safeParse(query.toUpperCase());
  const amount = parseAmountInCents(query);
  const contains = { contains: query, mode: "insensitive" as const };
  return {
    OR: [
      { customer: { name: contains } },
      { customer: { email: contains } },
      ...(status.success ? [{ status: status.data }] : []),
      ...(amount !== undefined ? [{ amount }] : []),
    ],
  };
}

export class InvoiceModel extends BaseModel<InvoiceShape> {
  constructor(invoice?: Invoice) {
    const shape: InvoiceShape = {
      base: invoice || ({} as Invoice),
      state: {
        status: "active",
        validation: {},
        message: undefined,
      },
    };

    super(InvoiceShapeSchema, shape);
  }

  // ===== CORE CRUD OPERATIONS =====

  static async create(
    data: CreateInvoice
  ): Promise<OperationResult<InvoiceWithCustomer>> {
    try {
      const validated = CreateInvoiceSchema.safeParse(data);
      if (!validated.success) {
        return {
          data: null,
          status: "error",
          message: "Missing Fields. Failed to Create Invoice.",
        };
      }
      const invoice = await getPrisma().invoice.create({
        data: validated.data,
        include: { customer: true },
      });

      return {
        data: invoice,
        status: "success",
        message: "Invoice created",
      };
    } catch (error) {
      console.error("Could not create invoice", error);
      return {
        data: null,
        status: "error",
        message: "Failed to create invoice",
      };
    }
  }

  static async update(
    id: string,
    data: UpdateInvoice
  ): Promise<OperationResult<InvoiceWithCustomer>> {
    try {
      const validated = UpdateInvoiceSchema.safeParse(data);
      if (!validated.success) {
        return {
          data: null,
          status: "error",
          message: "Missing Fields. Failed to Update Invoice.",
        };
      }

      const invoice = await getPrisma().invoice.update({
        where: { id },
        data: validated.data,
        include: { customer: true },
      });

      return {
        data: invoice,
        status: "success",
        message: "Invoice updated successfully",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Failed to update invoice",
      };
    }
  }

  static async delete(
    id: string
  ): Promise<OperationResult<InvoiceWithCustomer>> {
    try {
      const invoice = await getPrisma().invoice.delete({
        where: { id },
        include: { customer: true },
      });

      return {
        data: invoice,
        status: "success",
        message: "Invoice deleted successfully",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Failed to delete invoice",
      };
    }
  }

  // ===== QUERY OPERATIONS =====

  static async findById(
    id: string
  ): Promise<OperationResult<InvoiceWithCustomer>> {
    try {
      const invoice = await getPrisma().invoice.findUnique({
        where: { id },
        include: { customer: true },
      });

      if (!invoice) {
        return {
          data: null,
          status: "error",
          message: "Invoice not found",
        };
      }

      return {
        data: invoice,
        status: "success",
        message: "Invoice found",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Failed to find invoice",
      };
    }
  }

  static async findAll(
    options: {
      query?: string;
      page?: number;
      pageSize?: number;
    } = {}
  ): Promise<OperationResult<InvoiceWithCustomer[]>> {
    try {
      const { page = 1, pageSize = 10, query = "" } = options;
      const offset = (page - 1) * pageSize;

      const invoices = await getPrisma().invoice.findMany({
        where: invoiceFilter(query),
        skip: offset,
        take: pageSize,
        orderBy: { date: "desc" },
        include: { customer: true },
      });

      return {
        status: "success",
        data: invoices,
        message: "Invoices retrieved successfully",
      };
    } catch (error) {
      console.error("Error fetching invoices:", error);

      return {
        status: "error",
        data: null,
        message: `Failed to retrieve invoices: ${error}`,
      };
    }
  }

  static async count(query = ""): Promise<OperationResult<number>> {
    try {
      const count = await getPrisma().invoice.count({ where: invoiceFilter(query) });
      return {
        data: count,
        status: "success",
        message: "Count retrieved successfully"
      };
    } catch (error) {
      console.error("Error counting invoices:", error);
      return {
        data: null,
        status: "error",
        message: "Failed to retrieve count"
      };
    }
  }

  // ===== DASHBOARD & REPORTING =====
  static async getLatestWithCustomers(
    limit = 5
  ): Promise<OperationResult<InvoiceWithCustomer[]>> {
    try {
      const invoices = await getPrisma().invoice.findMany({
        take: limit,
        orderBy: { date: "desc" },
        include: { customer: true },
      });

      return {
        data: invoices,
        status: "success",
        message: "Latest invoices retrieved successfully",
      };
    } catch (error) {
      console.error("Error finding latest invoices:", error);
      return {
        data: null,
        status: "error",
        message: "Could not load the latest invoices.",
      };
    }
  }

  static async getInvoiceCountByStatus(): Promise<
    OperationResult<Record<InvoiceStatus, number>>
  > {
    try {
      // Define statuses array based on InvoiceStatus enum
      const statuses = [
        "PAID",
        "PENDING",
        "OVERDUE",
        "DRAFT",
      ] as InvoiceStatus[];

      const counts: Record<InvoiceStatus, number> = {
        PAID: 0,
        PENDING: 0,
        OVERDUE: 0,
        DRAFT: 0,
      };

      // Get counts for each status
      await Promise.all(
        statuses.map(async (status) => {
          counts[status] = await getPrisma().invoice.count({
            where: { status },
          });
        })
      );

      return {
        data: counts,
        status: "success",
        message: "Invoice counts by status retrieved successfully",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Error counting invoices by status:",
      };
    }
  }

  static async getTotalByStatus(
    status: InvoiceStatus
  ): Promise<OperationResult<number>> {
    try {
      const result = await getPrisma().invoice.aggregate({
        where: { status },
        _sum: { amount: true },
      });

      // Better handling of the Decimal value
      let total = 0;
      if (result._sum.amount) {
        // Convert Prisma Decimal to JavaScript number
        total = parseFloat(result._sum.amount.toString());
      }

      return {
        data: total,
        status: "success",
        message: `Total for ${status} invoices retrieved successfully`,
      };
    } catch (error) {
      console.error(`Error getting total for ${status} invoices:`, error);
      return {
        data: null, // Return 0 instead of null for consistency
        status: "error",
        message: `Error getting total for ${status} invoices`
      };
    }
  }
}
