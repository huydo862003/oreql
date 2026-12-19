use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// Parse Oracle `EXPLAIN PLAN FOR <statement>`
#[inline]
pub fn parse_oracle_explain(context: &mut ParserContext<'_>) {
  let second_idx = context.get_token_index_of_nth_significant::<OracleDialect>(1);
  if context.peek_nth_token::<OracleDialect>(second_idx).kind != OreqlSyntaxKind::KeywordPlan {
    context.parse_explain::<OracleDialect>();
    return;
  }
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // EXPLAIN
  context.eat_next_significant_token::<OracleDialect>(); // PLAN
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordFor);
  OracleDialect::parse_statement(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ExplainStatement);
}

/// Parse Oracle `ANALYZE TABLE table COMPUTE STATISTICS`
#[inline]
pub fn parse_oracle_analyze(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ANALYZE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable);
  OracleDialect::parse_table_reference(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordCompute);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordStatistics);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AnalyzeStatement);
}

/// Parse Oracle `FLASHBACK TABLE table TO BEFORE DROP`
#[inline]
pub fn parse_oracle_flashback(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // FLASHBACK
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTable);
  OracleDialect::parse_table_reference(context);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordTo);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordBefore);
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordDrop);
  context
    .builder
    .finish_node(OreqlSyntaxKind::FlashbackStatement);
}

/// Parse Oracle `MODEL DIMENSION BY (...) MEASURES (...) RULES (...)`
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
        let k = context.next_significant_kind::<OracleDialect>();
        if k == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if k == OreqlSyntaxKind::RParen {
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
