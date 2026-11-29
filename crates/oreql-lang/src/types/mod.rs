mod associativity;
pub mod diagnostic;
mod syntax;
mod text_range;

pub use associativity::{
  Associativity, ExpressionKind, InfixOperator, PostfixOperator, PrefixOperator,
};

pub use diagnostic::{OreqlDiagnostic, OreqlDiagnosticKind, OreqlDiagnosticSeverity};
pub use syntax::{
  AstNode, ChildrenSpan, OreqlSyntaxKind, OreqlSyntaxNode, OreqlSyntaxNodeMultiArena,
  SyntaxNodeChildrenIterator, SyntaxNodeData, SyntaxTree, SyntaxTreeBuilder,
};
pub use syntax::{OreqlString, OreqlStringPool};
pub use text_range::TextRange;

pub type SyntaxKindSet = enumset::EnumSet<OreqlSyntaxKind>;
pub type SyntaxKindMap<V> = rustc_hash::FxHashMap<OreqlSyntaxKind, V>;
pub type StaticStrSet = rustc_hash::FxHashSet<&'static str>;
