//! Eval/Form: execute a Form spec through the Form.
//!
//! As Eval/Algorithm executes an `AlgorithmSpec` through `ProcedureExecutor`,
//! Eval/Form executes a `ProgramSpec`. The Form's logic (linking, its runtime
//! through GraphFrame and TaskFrame, judgment and run management) lives in
//! `crate::form`; this executor only makes the call.

use std::sync::Arc;

use crate::form::{FormPrint, FormRequest, FormServer, FormServerError};
use crate::types::catalog::GraphCatalog;

pub struct FormExecutor {
    server: FormServer,
}

impl FormExecutor {
    pub fn new(server: FormServer) -> Self {
        Self { server }
    }

    pub fn server(&self) -> &FormServer {
        &self.server
    }

    pub fn execute(
        &self,
        request: FormRequest,
        catalog: Arc<dyn GraphCatalog>,
    ) -> Result<FormPrint, FormServerError> {
        self.server.run(request, catalog)
    }
}

impl Default for FormExecutor {
    fn default() -> Self {
        Self::new(FormServer::new())
    }
}
