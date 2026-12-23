use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `CREATE INDEX ... TABLESPACE name` or `PARALLEL [n]`
#[inline]
pub fn parse_oracle_index_tablespace_or_parallel(context: &mut ParserContext<'_>) {
  let kind = context.next_significant_kind::<OracleDialect>();
  context.eat_next_significant_token::<OracleDialect>(); // TABLESPACE or PARALLEL
  if kind == OreqlSyntaxKind::KeywordTablespace {
    OracleDialect::parse_identifier(context);
  } else if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::Number) {
    OracleDialect::parse_expression(context);
  }
}

/// [Dispatch handler] Parse Oracle `PARTITION BY RANGE (id) (PARTITION p1 VALUES LESS THAN (100))`
#[inline]
pub fn parse_oracle_partition_by_property(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // PARTITION BY
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordRange | OreqlSyntaxKind::KeywordList | OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<OracleDialect>();
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    OracleDialect::parse_atom(context);
  } else {
    OracleDialect::parse_expression(context);
  }
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::LParen) {
    let after_lparen = context.get_token_index_of_nth_significant::<OracleDialect>(1);
    if context.peek_nth_token::<OracleDialect>(after_lparen).kind
      == OreqlSyntaxKind::KeywordPartition
    {
      context.eat_next_significant_token::<OracleDialect>(); // (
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
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}
