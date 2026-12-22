use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `FOR JSON <AUTO|PATH> [, ROOT('...')] [, INCLUDE_NULL_VALUES] [, WITHOUT_ARRAY_WRAPPER]`
/// (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_tsql_for_json_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  context.eat_next_significant_token::<TsqlDialect>(); // JSON
  TsqlDialect::parse_identifier(context); // AUTO | PATH
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    TsqlDialect::parse_identifier(context);
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
      context.parse_parenthesized_expression_list::<TsqlDialect>();
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::ForJsonClause);
}

/// [Dispatch handler] Parse T-SQL `FOR XML <RAW|AUTO|EXPLICIT|PATH> [('el')] [, TYPE] [, ROOT [('el')]] [, ELEMENTS [XSINIL|ABSENT]] ...`
/// (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_tsql_for_xml_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  context.eat_next_significant_token::<TsqlDialect>(); // XML
  TsqlDialect::parse_identifier(context); // RAW | AUTO | EXPLICIT | PATH
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  while context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if kind.is_keyword_group() || kind == OreqlSyntaxKind::Identifier {
      context.eat_next_significant_token::<TsqlDialect>();
    } else {
      TsqlDialect::parse_identifier(context);
    }
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
      context.parse_parenthesized_expression_list::<TsqlDialect>();
    } else if matches!(
      context.next_significant_kind::<TsqlDialect>(),
      OreqlSyntaxKind::Identifier
    ) {
      context.eat_next_significant_token::<TsqlDialect>();
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::ForXmlClause);
}

/// [Dispatch handler] Parse T-SQL `FOR SYSTEM_TIME ...` table expression postfix
/// (wired via `table_expression_postfix_clauses`)
#[inline]
pub fn parse_tsql_for_system_time_clause(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  context.eat_next_significant_token::<TsqlDialect>(); // SYSTEM_TIME
  match context.next_significant_kind::<TsqlDialect>() {
    OreqlSyntaxKind::KeywordAs => {
      context.eat_next_significant_token::<TsqlDialect>(); // AS
      context.expect::<TsqlDialect>(
        OreqlSyntaxKind::KeywordOf,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "OF" },
      );
      TsqlDialect::parse_expression(context);
    }
    OreqlSyntaxKind::KeywordFrom => {
      context.eat_next_significant_token::<TsqlDialect>(); // FROM
      TsqlDialect::parse_expression(context);
      context.expect::<TsqlDialect>(
        OreqlSyntaxKind::KeywordTo,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
      );
      TsqlDialect::parse_expression(context);
    }
    OreqlSyntaxKind::KeywordBetween => {
      context.eat_next_significant_token::<TsqlDialect>(); // BETWEEN
      TsqlDialect::parse_expression(context);
      context.expect::<TsqlDialect>(
        OreqlSyntaxKind::KeywordAnd,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "AND" },
      );
      TsqlDialect::parse_expression(context);
    }
    OreqlSyntaxKind::Identifier => {
      // CONTAINED IN (start, end)
      context.eat_next_significant_token::<TsqlDialect>();
      context.expect::<TsqlDialect>(
        OreqlSyntaxKind::KeywordIn,
        crate::OreqlDiagnosticKind::ExpectedToken { expected: "IN" },
      );
      context.parse_parenthesized_expression_list::<TsqlDialect>();
    }
    OreqlSyntaxKind::KeywordAll => {
      context.eat_next_significant_token::<TsqlDialect>();
    }
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::ForSystemTimeExpression);
}
