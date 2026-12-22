use crate::OreqlSyntaxKind::{self, *};
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::BigqueryDialect;

/// [Dispatch handler] Parse `label: LOOP|WHILE|REPEAT|BEGIN stmts END ... label`
///
/// BigQuery extends standard PSM with optional statement labels.
/// The label is an identifier followed by `:` before a compound statement keyword.
/// A matching label may optionally appear after `END LOOP|WHILE|REPEAT|FOR`.
pub fn parse_bigquery_labeled_statement(context: &mut ParserContext<'_>) {
  debug_assert!(
    context
      .next_significant_kind::<BigqueryDialect>()
      .is_can_be_identifier_group()
      && context
        .peek_nth_significant_token::<BigqueryDialect>(1)
        .kind
        == OreqlSyntaxKind::Colon
  );
  context.builder.start_node();
  context.eat_next_significant_token::<BigqueryDialect>(); // label name
  context.eat_next_significant_token::<BigqueryDialect>(); // :
  // Parse the inner compound statement directly (bypass trailing-token cleanup)
  let config = BigqueryDialect::parser_config();
  if let Some((entry, _)) = config
    .statements
    .match_prefix::<BigqueryDialect>(context)
    && let Some(parse_fn) = entry.parse_fn
  {
    parse_fn(context);
  }
  // Optional closing label after END LOOP/WHILE/REPEAT/FOR
  if context
    .next_significant_kind::<BigqueryDialect>()
    .is_can_be_identifier_group()
  {
    context.eat_next_significant_token::<BigqueryDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::LabeledStatement);
}
