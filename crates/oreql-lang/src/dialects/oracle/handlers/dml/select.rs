use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Oracle `START WITH condition` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_oracle_start_with_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // START WITH
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::StartWithClause);
}

/// [Dispatch handler] Parse Oracle `CONNECT BY [NOCYCLE] condition` (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_oracle_connect_by_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // CONNECT BY
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordNocycle);
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ConnectByClause);
}

/// [Dispatch handler] Parse Oracle `MODEL DIMENSION BY (...) MEASURES (...) RULES (...)`
/// (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_oracle_model_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MODEL
  while !matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordWhere
      | OreqlSyntaxKind::KeywordGroupBy
      | OreqlSyntaxKind::KeywordHaving
      | OreqlSyntaxKind::KeywordOrderBy
      | OreqlSyntaxKind::KeywordUnion
      | OreqlSyntaxKind::KeywordIntersect
      | OreqlSyntaxKind::KeywordExcept
      | OreqlSyntaxKind::KeywordFor
      | OreqlSyntaxKind::KeywordFetch
      | OreqlSyntaxKind::KeywordOffset
      | OreqlSyntaxKind::Semicolon
      | OreqlSyntaxKind::CustomStatementDelimiter
      | OreqlSyntaxKind::RParen
      | OreqlSyntaxKind::Eof
  ) {
    if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
      let mut depth = 1usize;
      while depth > 0 && context.next_significant_kind::<OracleDialect>() != OreqlSyntaxKind::Eof {
        let next_kind = context.next_significant_kind::<OracleDialect>();
        if next_kind == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if next_kind == OreqlSyntaxKind::RParen {
          depth -= 1;
        }
        context.eat_next_significant_token::<OracleDialect>();
      }
    } else {
      context.eat_next_significant_token::<OracleDialect>();
    }
  }
  context.builder.finish_node(OreqlSyntaxKind::ModelClause);
}

/// [Dispatch handler] Parse Oracle `AS OF {TIMESTAMP | SCN} expr` table expression postfix
/// (wired via `table_expression_postfix_clauses`)
#[inline]
pub fn parse_oracle_as_of_postfix(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // AS
  context.eat_next_significant_token::<OracleDialect>(); // OF
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordTimestamp | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>(); // TIMESTAMP / SCN
  }
  OracleDialect::parse_expression(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleExpression);
}
