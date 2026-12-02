pub mod diagnostic;
mod dispatcher;
mod operator;
mod syntax;
mod text_range;

pub use dispatcher::{DispatchTable, SyntaxDispatchEntry, SyntaxDispatchTable};
pub use operator::{Associativity, InfixOperator, PostfixOperator, PrefixOperator};

pub use diagnostic::{OreqlDiagnostic, OreqlDiagnosticKind, OreqlDiagnosticSeverity};
pub use syntax::*;
pub use text_range::TextRange;

pub type SyntaxKindSet = enumset::EnumSet<OreqlSyntaxKind>;
pub type SyntaxKindMap<V> = rustc_hash::FxHashMap<OreqlSyntaxKind, V>;
pub type StaticStrSet = rustc_hash::FxHashSet<&'static str>;

/// (open, close) delimiter pair for string/comment/identifier quoting
pub type DelimiterPair = (&'static str, &'static str);
