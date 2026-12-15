import type { ReactNode } from "react";
import { notFound, redirect } from "next/navigation";
import { revalidatePath } from "next/cache";
import { saveRecord } from "./record";
import { InvoiceModel } from "@model/invoice";
import { InvoiceView } from "@view/invoice";
import { InvoiceInputSchema } from "@data/schema/invoice";
import createInvoice from "@/(controller)/invoices/actions/create";
import updateInvoice from "@/(controller)/invoices/actions/update";
import cancelInvoice from "@/(controller)/invoices/actions/cancel";

export class InvoiceController {
  /**
   * Displays the invoice creation form with breadcrumbs
   */
  static async createForm(): Promise<ReactNode> {
    const view = new InvoiceView();
    const result = await view.display("create", "jsx", {
      saveAction: createInvoice,
      cancelAction: cancelInvoice,
    });

    if (result.status === "error") {
      notFound();
    }

    return <>{result.data}</>;
  }

  /**
   * Renders the invoice edit form with breadcrumbs
   * @param id Invoice ID
   */
  static async editForm(id: string): Promise<ReactNode> {
    // Fetch the invoice data
    const invoiceResult = await InvoiceModel.findById(id);

    if (invoiceResult.status !== "success" || !invoiceResult.data) {
      notFound();
    }

    const invoice = invoiceResult.data;
    const view = new InvoiceView(invoice);

    const formResult = await view.display("edit", "jsx", {
      saveAction: updateInvoice.bind(null, id),
      cancelAction: cancelInvoice,
    });

    if (formResult.status === "error") {
      notFound();
    }

    return <>{formResult.data}</>;
  }

  /**
   * Cancels the invoice creation or editing
   */
  static async cancelInvoice() {
    revalidatePath("/invoices");
    redirect("/invoices");
  }

  static async save(id: string | null, form: FormData) {
    const draft = await saveRecord(form, InvoiceInputSchema, data =>
      id === null ? InvoiceModel.create(data) : InvoiceModel.update(id, data)
    );
    if (draft) return draft;
    revalidatePath("/dashboard");
    revalidatePath("/invoices");
    redirect("/invoices");
  }

  /**
   * Deletes an invoice
   * @param id Invoice ID
   */
  static async deleteInvoice(id: string): Promise<void> {
    // Fetch the customer data
    const result = await InvoiceModel.delete(id);

    if (result.status === "error") {
      notFound();
    }
    if (result.status === "success") {
      revalidatePath("/dashboard");
      revalidatePath("/invoices");
      redirect("/invoices");
    }
  }

  /**
   * Lists invoices with search and pagination
   * @param query Search query
   * @param page Page number
   * @param pageSize Items per page
   */
  static async listInvoices(
    query = "",
    page = 1,
    pageSize = 10
  ): Promise<ReactNode> {
    const result = await InvoiceModel.findAll({ query, page, pageSize });
    if (result.status !== "success" || !result.data) {
      return (
        <div className="text-center p-4">
          <h2 className="text-xl font-semibold">Error fetching invoice list</h2>
          <p className="text-gray-500">{result.message}</p>
        </div>
      );
    }

    // Create a view to transform domain objects to UI schema
    const view = new InvoiceView();

    const displayResult = await view.displayTable(result.data, await this.totalPages(pageSize, query));

    if (displayResult.status !== "success" || !displayResult.data) {
      return (
        <div className="text-center p-4">
          <h2 className="text-xl font-semibold">Error creating invoice list</h2>
          <p className="text-gray-500">{displayResult.message}</p>
        </div>
      );
    }

    return <>{displayResult.data}</>;
  }

  static async latestInvoices() {
    // Fetch latest invoices with customer data
    const result = await InvoiceModel.getLatestWithCustomers(5);
    if (result.status !== "success") {
      return <p role="alert">Latest invoices are unavailable.</p>;
    }

    // Create a view to transform domain objects to UI schema
    const view = new InvoiceView();

    // Transform invoices to list schema
    const displayResult = await view.displayLatest(result.data);

    if (displayResult.status !== "success" || !displayResult.data) {
      return (
        <div className="text-center p-4">
          <h2 className="text-xl font-semibold">Error creating invoice list</h2>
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
    const result = await InvoiceModel.count(query);
    if (result.status !== "success") {
      console.error("Error counting invoices:", result.message);
      return 0;
    }
    const totalInvoices = result.data;
    if (totalInvoices === 0) {
      return 0;
    }
    // Calculate total pages
    return Math.ceil(totalInvoices / pageSize);
  }
}
