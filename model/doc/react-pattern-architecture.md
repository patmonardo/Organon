# React Pattern Architecture: Model → Controller → View

## Current React Pattern

### The Perfect Fit

**Model:**
- Provides data (not a viewer)
- Offers special interfaces (fast Find methods)
- Not aware of Views
- **Model is not a Viewer**

**Controller:**
- Stands beneath Model and View
- More aware of Views than Models
- Gets perfect data from Model for View
- Orchestrates Model + View

**View:**
- Translates data to JSX via "Display" method
- Receives perfect data from Controller
- Not aware of Model directly

### Flow

```
Model (Data Provider)
    ↓ provides data
Controller (Orchestrator)
    ├─ Gets perfect data from Model
    ├─ Aware of View
    └─ Passes data to View
        ↓
View (Display Translator)
    ├─ Receives data from Controller
    ├─ Translates via "Display" method
    └─ Returns JSX
        ↓
Controller (Displays JSX)
    └─ Returns JSX to page
```

### Example

```typescript
// Model - provides data
export class CustomerModel {
  static async findById(id: string) {
    // Fast Find method
    return await db.customer.findUnique({ where: { id } });
  }
}

// Controller - orchestrates
export class CustomerController {
  static async editForm(id: string) {
    // Gets perfect data from Model
    const customer = await CustomerModel.findById(id);
    
    // Aware of View, passes data
    const view = new CustomerView();
    const result = await view.display("edit", "jsx", {
      data: customer, // Perfect data for View
    });
    
    // Controller displays JSX
    return <>{result.data}</>;
  }
}

// View - translates to JSX
export class CustomerView {
  async display(mode: string, format: string, options: any) {
    // Receives perfect data from Controller
    const { data } = options;
    
    // Translates via Display method
    return {
      status: "success",
      data: <CustomerForm data={data} />, // JSX
    };
  }
}
```

## Key Principles

### 1. Model is Not a Viewer

**Model:**
- Provides data
- Offers special interfaces
- Not aware of Views
- **Not a Viewer**

### 2. Controller is Aware of Views

**Controller:**
- More aware of Views than Models
- Gets perfect data from Model
- Passes perfect data to View
- Orchestrates the flow

### 3. View Translates to JSX

**View:**
- Receives perfect data from Controller
- Translates via "Display" method
- Returns JSX
- Not aware of Model directly
