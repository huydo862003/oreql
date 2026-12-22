use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::dml::parse_tsql_expression_list;

/// [Dispatch handler] Parse T-SQL `SEND ON CONVERSATION handle [MESSAGE TYPE msg_type] [(msg_body)]`
/// (wired via statement dispatch table)
#[inline]
pub fn parse_tsql_send_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // SEND
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordOn,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordConversation,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONVERSATION",
    },
  );
  parse_tsql_expression_list(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordMessage) {
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::KeywordType,
      crate::OreqlDiagnosticKind::ExpectedToken { expected: "TYPE" },
    );
    TsqlDialect::parse_identifier(context);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  context.builder.finish_node(OreqlSyntaxKind::SendStatement);
}
