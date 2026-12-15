import type { ReactNode } from "react";
import { notFound, redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { saveRecord } from "./record";
import { CustomerInputSchema } from "@data/schema/customer";
import { CustomerModel } from "@model/customer";
import { CustomerView } from "@view/customer";
import createCustomer from "@/(controller)/customers/actions/create";
import updateCustomer from "@/(controller)/customers/actions/update";
import cancelCustomer from "@/(controller)/customers/actions/cancel";

export class CustomerController {
  /**
   * Displays the customer creation form with breadcrumbs
   */
  static async createForm(): Promise<ReactNode> {
    const view = new CustomerView();
    const result = await view.display("create", "jsx", {
      saveAction: createCustomer,
      cancelAction: cancelCustomer,
    });

    if (result.status === "error") {
      notFound();
    }

    return <>{result.data}</>;
  }

  /**
   * Renders the customer edit form with breadcrumbs
   * @param id Customer ID
   */
  static async editForm(id: string): Promise<ReactNode> {
    // Fetch the customer data
    const customerResult = await CustomerModel.findById(id);

    if (customerResult.status !== "success" || !customerResult.data) {
      notFound();
    }

    const customer = customerResult.data;
    const view = new CustomerView(customer);

    const formResult = await view.display("edit", "jsx", {
      saveAction: updateCustomer.bind(null, id),
      cancelAction: cancelCustomer,
    });

    if (formResult.status === "error") {
      notFound();
    }

    return <>{formResult.data}</>;
  }

  /**
   * Cancels the customer creation or editing
   */
  static async cancelCustomer() {
    revalidatePath("/customers");
    redirect("/customers");
  }

  static async save(id: string | null, form: FormData) {
    const draft = await saveRecord(form, CustomerInputSchema, data =>
      id === null ? CustomerModel.create(data) : CustomerModel.update(id, data)
    );
    if (draft) return draft;
    revalidatePath("/dashboard");
    revalidatePath("/customers");
    redirect("/customers");
  }

  /**
   * Deletes a customer
   * @param id Customer ID
   */
  static async deleteCustomer(id: string): Promise<void> {
    // Fetch the customer data
    const result = await CustomerModel.delete(id);

    if (result.status === "error") {
      notFound();
    }
    if (result.status === "success") {
      revalidatePath("/dashboard");
      revalidatePath("/customers");
      redirect("/customers");
    }
  }

  /**
   * Lists customers with search and pagination
   * @param query Search query
   * @param page Page number
   * @param pageSize Items per page
   */
  static async listCustomers(query = "", page = 1): Promise<ReactNode> {
    // Fetch data with pagination and search
    const result = await CustomerModel.findAll({ query, page, pageSize: 10 });

    if (result.status !== "success") {
      return (
        <div className="text-center p-4">
          <h2 className="text-xl font-semibold">Error</h2>
          <p className="text-gray-500">{result.message}</p>
        </div>
      );
    }

    // Get total pages
    const totalPages = await this.totalPages(10, query);

    // Use the view to display the table
    const view = new CustomerView();
    const displayResult = await view.displayTable(result.data, totalPages);
    if (displayResult.status === "error") {
      return (
        <div className="text-center p-4">
          <h2 className="text-xl font-semibold">Error</h2>
          <p className="text-gray-500">{displayResult.message}</p>
        </div>
      );
    }
    return <>{displayResult.data}</>;
  }

  /**
   * Get total pages for pagination
   */
  static async totalPages(pageSize = 10, query = ""): Promise<number> {
    const totalCustomers = await CustomerModel.count(query);
    return Math.ceil(totalCustomers / pageSize);
  }
}
