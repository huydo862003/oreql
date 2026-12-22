use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `ALTER INDEX name REBUILD|UNUSABLE|MONITORING USAGE|RENAME TO|...`
#[inline]
pub fn parse_oracle_alter_index(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // INDEX
  OracleDialect::parse_name_reference(context);

  // Peek the next significant token to dispatch on identifier values
  // REBUILD, UNUSABLE, MONITORING are all Identifiers (not keywords) in Oracle's tokenizer
  if context.next_significant_kind::<OracleDialect>() == OreqlSyntaxKind::Identifier {
    let token = context.peek_next_significant_token::<OracleDialect>();
    let start = token.string.start_byte_offset as usize;
    let end = token.string.end_byte_offset as usize;
    let text = &context.source_bytes()[start..end];
    match text {
      b"REBUILD" => {
        context.builder.start_node();
        context.eat_next_significant_token::<OracleDialect>(); // REBUILD
        // Optional ONLINE
        context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordOnline);
        context
          .builder
          .finish_node(OreqlSyntaxKind::OracleAlterIndexRebuildClause);
      }
      b"UNUSABLE" => {
        context.builder.start_node();
        context.eat_next_significant_token::<OracleDialect>(); // UNUSABLE
        context
          .builder
          .finish_node(OreqlSyntaxKind::OracleAlterIndexUnusableClause);
      }
      b"MONITORING" => {
        context.builder.start_node();
        context.eat_next_significant_token::<OracleDialect>(); // MONITORING
        // Expect USAGE
        context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordUsage);
        context
          .builder
          .finish_node(OreqlSyntaxKind::OracleAlterIndexMonitoringUsageClause);
      }
      _ => {
        // Fall through to default alter_object_actions dispatch
        OracleDialect::parse_alter_object_actions(context);
      }
    }
  } else {
    // Use standard alter_object_actions for RENAME TO, SET SCHEMA,
    OracleDialect::parse_alter_object_actions(context);
  }

  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterIndexStatement);
}
