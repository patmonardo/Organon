//! Evaluation Code Generation
//!
//! This module contains macros for generating evaluation infrastructure:
//! - `value_type_table!` - Master projector for property types
//! - Property descriptor generation
//! - Functor implementations (Gross ↔ Subtle)

// Import the macro from the eval_macro module
#[macro_use]
mod eval_macro;

// Note: The main value_type_table! macro is now in codegen/values
// and is available via projection::codegen::value_type_table!
