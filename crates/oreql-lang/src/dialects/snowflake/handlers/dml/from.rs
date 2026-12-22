use crate::OreqlSyntaxKind::*;
use crate::base_dialect::{DialectParser, FromTablesConfig, ParserContext};
use crate::dialects::SnowflakeDialect;

/// [Backbone handler] Parse Snowflake grant grantee suffix
/// (ROLE/SHARE/USER is consumed as the grantee name, so this handler consumes the identifier that follows)
pub fn parse_snowflake_grant_grantee_suffix(context: &mut ParserContext<'_>) {
  if context.is_at_significant_kind::<SnowflakeDialect>(Identifier) {
    SnowflakeDialect::parse_identifier(context);
  }
}

/// [Backbone handler] Parse Snowflake FROM tables with ASOF JOIN MATCH_CONDITION support
pub fn parse_snowflake_from_tables(context: &mut ParserContext<'_>) {
  let config = FromTablesConfig::from_dialect::<SnowflakeDialect>();
  let join_checkpoint = context.builder.checkpoint();

  SnowflakeDialect::parse_table_expression(context);

  loop {
    let kind = context.next_significant_kind::<SnowflakeDialect>();

    if context.eat_if::<SnowflakeDialect>(Comma) {
      SnowflakeDialect::parse_table_expression(context);
      continue;
    }

    let is_join_start = kind == KeywordJoin
      || config.join_side_keywords.contains(kind)
      || config.join_kind_keywords.contains(kind)
      || config.join_method_keywords.contains(kind);

    if is_join_start {
      context.builder.start_node_at(join_checkpoint);
      loop {
        let next = context.next_significant_kind::<SnowflakeDialect>();
        if config.join_method_keywords.contains(next)
          || config.join_side_keywords.contains(next)
          || config.join_kind_keywords.contains(next)
        {
          context.eat_next_significant_token::<SnowflakeDialect>();
        } else {
          break;
        }
      }
      if !context.eat_if::<SnowflakeDialect>(KeywordJoin) {
        context.eat_if::<SnowflakeDialect>(KeywordApply);
      }
      SnowflakeDialect::parse_table_expression(context);
      // Snowflake ASOF JOIN MATCH_CONDITION (cond)
      if context.is_at_significant_kind::<SnowflakeDialect>(KeywordMatchCondition) {
        crate::dialects::snowflake::handlers::parse_snowflake_match_condition_clause(context);
      }
      if context.is_at_significant_kind::<SnowflakeDialect>(KeywordOn) {
        context.builder.start_node();
        context.eat_next_significant_token::<SnowflakeDialect>(); // ON
        SnowflakeDialect::parse_expression(context);
        context.builder.finish_node(JoinOnClause);
      } else if context.is_at_significant_kind::<SnowflakeDialect>(KeywordUsing) {
        context.builder.start_node();
        context.eat_next_significant_token::<SnowflakeDialect>(); // USING
        context.parse_parenthesized_column_reference_list::<SnowflakeDialect>();
        context.builder.finish_node(JoinUsingClause);
      }
      context.builder.finish_node(JoinExpression);
      continue;
    }

    break;
  }
}
