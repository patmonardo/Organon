//! Shared AST behavior used by FlowQuery's Node and NodeReference.
//! Rust traits supply the overridable behavior of TS inheritance. This first
//! protocol covers value and classification hooks; mutable tree ownership is
//! not implemented here. The existing gql_ir::AstNode is a query description.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

pub trait AstNode {
    type Value;
    fn value(&self) -> Option<&Self::Value>;
    fn introduces_scope(&self) -> bool {
        false
    }
    fn is_operator(&self) -> bool {
        false
    }
    fn is_operand(&self) -> bool {
        !self.is_operator()
    }
    fn precedence(&self) -> usize {
        0
    }
    fn left_associative(&self) -> bool {
        false
    }
}
