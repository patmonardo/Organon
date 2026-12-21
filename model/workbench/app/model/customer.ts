//@model/customer.ts
import { Prisma } from "../../generated/prisma/client";
import { getPrisma } from "@data/client";
import type { OperationResult } from "@/data/schema/base";
import type {
  Customer,
  CustomerShape,
  CreateCustomer,
  UpdateCustomer,
} from "@/data/schema/customer";
import {
  CustomerShapeSchema,
  CreateCustomerSchema,
  UpdateCustomerSchema,
} from "@/data/schema/customer";
import { BaseModel } from "./base";

function customerFilter(query: string) {
  if (!query) return {};
  const contains = { contains: query, mode: "insensitive" as const };
  return { OR: [{ name: contains }, { email: contains }] };
}

function saveFailure(error: unknown): OperationResult<Customer> {
  if (error instanceof Prisma.PrismaClientKnownRequestError && error.code === "P2002") {
    const message = "A customer already uses this email.";
    return { data: null, status: "error", message, errors: { email: [message] } };
  }
  return { data: null, status: "error", message: "Could not save this customer. Please try again." };
}

export class CustomerModel extends BaseModel<CustomerShape> {
  constructor(customer?: Customer) {
    // Initialize with a shape that has the customer data and default state
    const shape: CustomerShape = {
      base: customer || ({} as Customer),
      state: {
        status: "active",
        validation: {},
        message: undefined,
      },
    };

    super(CustomerShapeSchema, shape);
  }

  // Add customer-specific methods
  isActive(): boolean {
    return this.state.status === "active";
  }

  static async create(
    data: CreateCustomer
  ): Promise<OperationResult<Customer>> {
    try {
      const validated = CreateCustomerSchema.safeParse(data);
      if (!validated.success) {
        return {
          data: null,
          status: "error",
          message: "Missing Fields. Failed to Create Customer.",
        };
      }
      const customer = await getPrisma().customer.create({
        data: {
          name: validated.data.name,
          email: validated.data.email,
          imageUrl: validated.data.imageUrl,
        },
      });

      return {
        data: customer,
        status: "success",
        message: "Customer created",
      };
    } catch (error) {
      return saveFailure(error);
    }
  }

  // Example of using map() to transform the shape
  markAsArchived(): CustomerModel {
    const archivedShape = this.map((shape) => ({
      ...shape,
      state: {
        ...shape.state,
        status: "archived",
      },
    }));

    return new CustomerModel(archivedShape.base);
  }

  static async update(
    id: string,
    data: UpdateCustomer
  ): Promise<OperationResult<Customer>> {
    try {
      const validated = UpdateCustomerSchema.safeParse(data);
      if (!validated.success) {
        return {
          data: null,
          status: "error",
          message: "Missing Fields. Failed to Update Customer.",
        };
      }
      const customer = await getPrisma().customer.update({
        where: { id },
        data: {
          ...validated.data,
        },
      });

      return {
        data: customer,
        status: "success",
        message: "Customer updated successfully",
      };
    } catch (error) {
      return saveFailure(error);
    }
  }

  static async findById(id: string): Promise<OperationResult<Customer>> {
    try {
      const customer = await getPrisma().customer.findUnique({
        where: { id },
      });

      if (!customer) {
        return {
          data: null,
          status: "error",
          message: "Customer not found",
        };
      }

      return {
        data: customer,
        status: "success",
        message: "Customer found",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Failed to find Customer",
      };
    }
  }

  static async hasInvoices(id: string) {
    return (await getPrisma().invoice.count({ where: { customerId: id } })) > 0;
  }

  static async invoiceOptions() {
    return getPrisma().customer.findMany({
      select: { id: true, name: true },
      orderBy: { name: "asc" },
    });
  }

  static async findAll(options: {
    query?: string;
    page?: number;
    pageSize?: number;
  } = {}): Promise<OperationResult<Customer[]>> {
    try {
      let customers: Customer[] = [];

      const { page = 1, pageSize = 10, query = '' } = options;
      const offset = (page - 1) * pageSize;

      customers = await getPrisma().customer.findMany({
        where: customerFilter(query),
        skip: offset,
        take: pageSize,
        orderBy: { name: 'asc' },
      });

      return {
        status: "success",
        data: customers,
        message: "Customers retrieved successfully",
      };
    } catch (error) {
      console.error("Error fetching customers:", error);
      return {
        status: "error",
        data: null,
        message: "Failed to retrieve customers",
      };
    }
  }

  static async count(query = "") {
    return await getPrisma().customer.count({ where: customerFilter(query) });
  }

  static async delete(id: string): Promise<OperationResult<Customer>> {
    try {
      const customer = await getPrisma().customer.delete({
        where: { id },
      });

      return {
        data: customer as Customer,
        status: "success",
        message: "Customer deleted successfully",
      };
    } catch (error) {
      return {
        data: null,
        status: "error",
        message: "Failed to delete Customer",
      };
    }
  }
}
