use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext, TableExpressionConfig};
use crate::dialects::DuckdbDialect;

/// [Backbone handler] Parse DuckDB table expression, handling prefix alias syntax: `alias: table_expr`
pub fn parse_duckdb_table_expression(context: &mut ParserContext<'_>) {
  // Look ahead: is the first token an identifier followed by a Colon?
  // If so, this is a prefix alias: `alias: <table_expr>`
  let config = &TableExpressionConfig::from_dialect::<DuckdbDialect>();
  let first_kind = context.next_significant_kind::<DuckdbDialect>();
  let is_identifier = matches!(first_kind, OreqlSyntaxKind::Identifier)
    || config.table_alias_tokens.contains(first_kind);
  if is_identifier {
    let second_kind = context.peek_nth_significant_token::<DuckdbDialect>(1).kind;
    if second_kind == OreqlSyntaxKind::Colon {
      // Prefix alias syntax: `alias: table_expr`
      // Build: (TableExpression (TableAliasExpression <table_ref> <alias>))
      let table_checkpoint = context.builder.checkpoint();
      // eat alias first so it appears first in the token stream
      context.eat_next_significant_token::<DuckdbDialect>(); // alias identifier
      context.eat_next_significant_token::<DuckdbDialect>(); // :
      // Parse the actual table reference (name or TVF)
      DuckdbDialect::parse_name_reference(context);
      // If TVF: name(args)
      let tvf_checkpoint = context.builder.checkpoint();
      if context.is_at_significant_kind::<DuckdbDialect>(OreqlSyntaxKind::LParen) {
        context.builder.start_node_at(tvf_checkpoint);
        DuckdbDialect::parse_function_call_args(context);
        context.builder.finish_node(OreqlSyntaxKind::CallExpression);
      }
      // Wrap alias + colon + table in TableAliasExpression, then TableExpression
      context.builder.start_node_at(table_checkpoint);
      context
        .builder
        .finish_node(OreqlSyntaxKind::TableAliasExpression);
      context.builder.start_node_at(table_checkpoint);
      context
        .builder
        .finish_node(OreqlSyntaxKind::TableExpression);
      return;
    }
  }
  // Fall through to base implementation
  context.parse_table_expression::<DuckdbDialect>(config);
}
