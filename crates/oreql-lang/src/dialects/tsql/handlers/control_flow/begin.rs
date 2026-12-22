use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;
use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// [Dispatch handler] Parse T-SQL `BEGIN [TRAN[SACTION] | DISTRIBUTED TRAN | DIALOG ... | stmt ... END]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_begin_statement(context: &mut ParserContext<'_>) {
  let second = context.peek_nth_significant_token::<TsqlDialect>(1).kind;
  if second == OreqlSyntaxKind::KeywordTransaction {
    context.parse_begin::<TsqlDialect>();
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // BEGIN
  if second == OreqlSyntaxKind::KeywordDialog {
    context.eat_next_significant_token::<TsqlDialect>(); // DIALOG
    context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordConversation);
    TsqlDialect::parse_expression(context); // handle
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordFrom) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordService);
      TsqlDialect::parse_expression(context);
    }
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordTo) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordService);
      TsqlDialect::parse_expression(context);
    }
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordOn) {
      context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordContract);
      TsqlDialect::parse_expression(context);
    }
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
      parse_tsql_with_clause(context);
    }
    context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
    return;
  }
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordEnd | OreqlSyntaxKind::Eof
  ) {
    TsqlDialect::parse_statement(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordEnd,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "END" },
  );
  context.builder.finish_node(OreqlSyntaxKind::BeginStatement);
}
