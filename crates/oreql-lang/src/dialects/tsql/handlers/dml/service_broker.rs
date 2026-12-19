use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

use crate::dialects::tsql::handlers::ddl::parse_tsql_with_clause;

use super::parse_tsql_expression_list;

/// Parse T-SQL `RECEIVE [TOP (n)] cols FROM queue [INTO table] [WHERE ...]`
#[inline]
pub fn parse_tsql_receive_statement(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // RECEIVE
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordTop) {
    context.parse_select_top_modifier::<TsqlDialect>();
  }
  if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordFrom) {
    parse_tsql_expression_list(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordFrom,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FROM" },
  );
  TsqlDialect::parse_table_reference(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordInto) {
    context.builder.start_node();
    context.eat_next_significant_token::<TsqlDialect>(); // INTO
    TsqlDialect::parse_table_reference(context);
    context.builder.finish_node(OreqlSyntaxKind::IntoClause);
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWhere) {
    TsqlDialect::parse_where_clause(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ReceiveStatement);
}

/// Parse T-SQL `SEND ON CONVERSATION handle [MESSAGE TYPE msg_type] [(msg_body)]`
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

/// Parse T-SQL `END CONVERSATION handle [WITH ...]`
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
