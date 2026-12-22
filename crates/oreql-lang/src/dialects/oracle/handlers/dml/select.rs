use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/* Dispatch handlers */

/// [Dispatch handler] Parse Oracle `PIPE ROW(expr)` pipelined function row return
#[inline]
pub fn parse_oracle_pipe_row(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // PIPE
  context.eat_next_significant_token::<OracleDialect>(); // ROW
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    OracleDialect::parse_expression(context);
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PipeRowStatement);
}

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

/// [Dispatch handler] Parse Oracle `@dblink` remote table access suffix (wired via `table_expression_postfixes`)
#[inline]
pub fn parse_oracle_dblink_postfix(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::At));
  context.eat_next_significant_token::<OracleDialect>(); // @
  OracleDialect::parse_identifier(context); // dblink name
  context
    .builder
    .finish_node(OreqlSyntaxKind::DbLinkExpression);
}

/// [Dispatch handler] Parse Oracle `SAMPLE([BLOCK] n) [SEED(m)]` (wired via `table_expression_postfixes`)
#[inline]
pub fn parse_oracle_sample_postfix(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // SAMPLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordBlock);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen);
  OracleDialect::parse_expression(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  // Optional SEED(m)
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordSeed) {
    context.eat_next_significant_token::<OracleDialect>(); // SEED
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen);
    OracleDialect::parse_expression(context);
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleClause);
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableSampleExpression);
}

/// [Dispatch handler] Parse Oracle `WITH READ ONLY` inline view constraint (wired via `select_post_from_clauses`)
#[inline]
pub fn parse_oracle_read_only_clause(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // WITH
  context.eat_next_significant_token::<OracleDialect>(); // READ
  context.eat_next_significant_token::<OracleDialect>(); // ONLY
  context.builder.finish_node(OreqlSyntaxKind::ReadOnlyClause);
}

/// [Dispatch handler] Parse Oracle `AS OF PERIOD FOR p ts` application-time AS OF query
/// (wired via `table_expression_postfixes`)
#[inline]
pub fn parse_oracle_as_of_period_for(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<OracleDialect>(); // AS
  context.eat_next_significant_token::<OracleDialect>(); // OF
  context.eat_next_significant_token::<OracleDialect>(); // PERIOD
  context.eat_next_significant_token::<OracleDialect>(); // FOR
  OracleDialect::parse_identifier(context); // period_name
  OracleDialect::parse_expression(context); // timestamp expr
  context
    .builder
    .finish_node(OreqlSyntaxKind::VersionsBetweenExpression);
}
