mod alter_table;
mod create_event;
mod create_index;
mod create_view;
mod properties;
mod rename;

pub use alter_table::*;
pub use create_event::*;
pub use create_index::*;
pub use create_view::*;
pub use properties::*;
pub use rename::*;

use crate::base_dialect::ParserContext;
use crate::dialects::MysqlDialect;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// Consume balanced parenthesized tokens starting at `LParen`
pub(super) fn eat_balanced_parens(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<MysqlDialect>(OreqlSyntaxKind::LParen));
  context.eat_next_significant_token::<MysqlDialect>();
  let mut depth: usize = 1;
  while depth > 0 {
    let kind = context.next_significant_kind::<MysqlDialect>();
    if matches!(
      kind,
      OreqlSyntaxKind::Eof | OreqlSyntaxKind::Semicolon | OreqlSyntaxKind::CustomStatementDelimiter
    ) {
      break;
    }
    if kind == OreqlSyntaxKind::LParen {
      depth += 1;
    } else if kind == OreqlSyntaxKind::RParen {
      depth -= 1;
      if depth == 0 {
        break;
      }
    }
    context.eat_next_significant_token::<MysqlDialect>();
  }
  context.expect::<MysqlDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
}

/// Parse a `CREATE TABLE` property whose value expression must stop before `KeywordCollate` (prec 95)
pub(super) fn parse_bounded_expr_table_property(
  context: &mut ParserContext<'_>,
  node_kind: OreqlSyntaxKind,
) {
  use crate::base_dialect::ExpressionConfig;
  context.builder.start_node();
  context.eat_next_significant_token::<MysqlDialect>();
  context.eat_if::<MysqlDialect>(OreqlSyntaxKind::Eq);
  let expr_config = ExpressionConfig::from_dialect::<MysqlDialect>();
  context.parse_expression_binding_power::<MysqlDialect>(&expr_config, 96);
  context.builder.finish_node(node_kind);
}
