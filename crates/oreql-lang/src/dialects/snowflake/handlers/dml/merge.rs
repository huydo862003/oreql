use crate::OreqlSyntaxKind;
use crate::base_dialect::ParserContext;
use crate::dialects::SnowflakeDialect;

impl ParserContext<'_> {
  /// [Snowflake] Parse `UPDATE ALL BY NAME` in a MERGE WHEN clause
  pub fn parse_snowflake_merge_update_all_by_name(&mut self) {
    debug_assert!(self.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordUpdate));
    self.eat_next_significant_token::<SnowflakeDialect>(); // UPDATE
    self.eat_next_significant_token::<SnowflakeDialect>(); // ALL
    self.eat_next_significant_token::<SnowflakeDialect>(); // BY
    self.eat_next_significant_token::<SnowflakeDialect>(); // NAME (Identifier)
  }

  /// [Snowflake] Parse `INSERT ALL BY NAME` in a MERGE WHEN clause
  pub fn parse_snowflake_merge_insert_all_by_name(&mut self) {
    debug_assert!(self.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordInsert));
    self.eat_next_significant_token::<SnowflakeDialect>(); // INSERT
    self.eat_next_significant_token::<SnowflakeDialect>(); // ALL
    self.eat_next_significant_token::<SnowflakeDialect>(); // BY
    self.eat_next_significant_token::<SnowflakeDialect>(); // NAME (Identifier)
  }
}
