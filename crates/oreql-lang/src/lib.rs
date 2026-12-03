extern crate self as oreql_lang;

pub mod base_dialect;
pub mod dialects;
#[cfg(test)]
mod tests;
pub mod types;

pub use types::TextRange;
pub use types::{
  AstNode, ChildrenSpan, OreqlDiagnostic, OreqlDiagnosticKind, OreqlDiagnosticSeverity,
  OreqlString, OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxNode, OreqlSyntaxNodeId,
  OreqlSyntaxTree, SyntaxNodeData, SyntaxTreeBuilder,
};
