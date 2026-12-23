use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

/// [Dispatch handler] Parse T-SQL `END CONVERSATION handle [WITH ...]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_end_conversation_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // END
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordConversation,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONVERSATION",
    },
  );
  TsqlDialect::parse_expression(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    parse_tsql_with_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::EndConversationStatement);
}
