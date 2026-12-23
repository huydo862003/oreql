mod drop_function;
mod drop_group;
mod drop_library;
mod drop_masking_policy;
mod drop_procedure;

pub use drop_function::*;
pub use drop_group::*;
pub use drop_library::*;
pub use drop_masking_policy::*;
pub use drop_procedure::*;

use crate::OreqlSyntaxKind::*;
use crate::base_dialect::ParserContext;
use crate::dialects::RedshiftDialect;

/// Eat `(type, type, ...)` parameter list of a function/procedure signature
pub(super) fn eat_param_list(context: &mut ParserContext<'_>) {
  if context.next_significant_kind::<RedshiftDialect>() == LParen {
    context.eat_next_significant_token::<RedshiftDialect>(); // (
    while !matches!(
      context.next_significant_kind::<RedshiftDialect>(),
      RParen | Eof | Semicolon | CustomStatementDelimiter | CustomBatchDelimiter
    ) {
      context.eat_next_significant_token::<RedshiftDialect>();
    }
    if context.next_significant_kind::<RedshiftDialect>() == RParen {
      context.eat_next_significant_token::<RedshiftDialect>(); // )
    }
  }
}
