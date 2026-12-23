use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `OPTION (query_hint, ...)`
/// (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_tsql_option_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // OPTION
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  while !matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
  ) {
    let kind = context.next_significant_kind::<TsqlDialect>();
    if kind == OreqlSyntaxKind::LParen {
      context.parse_parenthesized_expression_list::<TsqlDialect>();
    } else if matches!(
      kind,
      OreqlSyntaxKind::Number | OreqlSyntaxKind::String
    ) {
      TsqlDialect::parse_expression(context);
    } else {
      context.eat_next_significant_token::<TsqlDialect>();
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::OptionClause);
}

/// [Dispatch handler] Parse T-SQL `WITH (table_hint, ...)` or `WITH (col_def, ...)` table expression postfix
/// (wired via `table_expression_postfix_clauses`)
#[inline]
pub fn parse_tsql_table_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::LParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  if !context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::RParen) {
    loop {
      let kind = context.next_significant_kind::<TsqlDialect>();
      if kind.is_keyword_group() || kind == OreqlSyntaxKind::Identifier {
        context.eat_next_significant_token::<TsqlDialect>();
      } else {
        TsqlDialect::parse_identifier(context);
      }
      if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
        context.parse_parenthesized_expression_list::<TsqlDialect>();
      } else if !matches!(
        context.next_significant_kind::<TsqlDialect>(),
        OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
      ) {
        // Schema column definition: `col data_type [path | AS JSON]`
        TsqlDialect::parse_data_type(context);
        if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordAs) {
          TsqlDialect::parse_identifier(context);
        } else if !matches!(
          context.next_significant_kind::<TsqlDialect>(),
          OreqlSyntaxKind::Comma | OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
        ) {
          TsqlDialect::parse_expression(context);
        }
      }
      if !context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context.builder.finish_node(OreqlSyntaxKind::WithProperty);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableWithExpression);
}
