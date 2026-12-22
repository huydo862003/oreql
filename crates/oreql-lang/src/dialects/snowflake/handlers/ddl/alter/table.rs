use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::SnowflakeDialect;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

/// [Dispatch handler] Parse Snowflake `ALTER TABLE t SWAP WITH other_table`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_swap_with(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordSwap));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // SWAP
  context.eat_next_significant_token::<SnowflakeDialect>(); // WITH
  SnowflakeDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableSwapWithClause);
}

/// [Dispatch handler] Parse Snowflake `SET key = value` for identifier-keyed table options
/// e.g. `SET CHANGE_TRACKING = TRUE`, `SET ENABLE_SCHEMA_EVOLUTION = TRUE`
/// (wired via `alter_table_set_options` with `Identifier` catchall)
#[inline]
pub fn parse_snowflake_alter_table_set_key_value(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  SnowflakeDialect::parse_identifier(context); // key
  context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::Eq);
  SnowflakeDialect::parse_expression(context); // value
  context
    .builder
    .finish_node(OreqlSyntaxKind::TableKeyValueProperty);
}

/// [Dispatch handler] Parse Snowflake `SUSPEND RECLUSTER` / `RESUME RECLUSTER` / `DROP CLUSTERING KEY`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_recluster(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // SUSPEND or RESUME or DROP
  context.eat_next_significant_token::<SnowflakeDialect>(); // RECLUSTER or CLUSTERING
  // For DROP CLUSTERING KEY: eat the KEY token
  context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::KeywordKey);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableReclusterAction);
}

/// [Dispatch handler] Parse Snowflake `UNSET option_name [, ...]`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_unset(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordUnset));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // UNSET
  SnowflakeDialect::parse_identifier(context);
  while context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::Comma) {
    SnowflakeDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableUnsetAction);
}

/// [Dispatch handler] Parse Snowflake `ADD ROW ACCESS POLICY name ON (cols)`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_add_row_access_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // ADD
  context.eat_next_significant_token::<SnowflakeDialect>(); // ROW
  context.eat_next_significant_token::<SnowflakeDialect>(); // ACCESS
  context.eat_next_significant_token::<SnowflakeDialect>(); // POLICY
  SnowflakeDialect::parse_identifier(context); // policy name
  context.expect::<SnowflakeDialect>(
    OreqlSyntaxKind::KeywordOn,
    OreqlDiagnosticKind::ExpectedToken { expected: "ON" },
  );
  context.expect::<SnowflakeDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  SnowflakeDialect::parse_identifier(context);
  while context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::Comma) {
    SnowflakeDialect::parse_identifier(context);
  }
  context.expect::<SnowflakeDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableAddRowAccessPolicyAction);
}

/// [Dispatch handler] Parse Snowflake `DROP ROW ACCESS POLICY name`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_drop_row_access_policy(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // DROP
  context.eat_next_significant_token::<SnowflakeDialect>(); // ROW
  context.eat_next_significant_token::<SnowflakeDialect>(); // ACCESS
  context.eat_next_significant_token::<SnowflakeDialect>(); // POLICY
  SnowflakeDialect::parse_identifier(context); // policy name
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDropRowAccessPolicyAction);
}

/// [Dispatch handler] Parse Snowflake `SET TAG name = 'val'` / `UNSET TAG name`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_tag_action(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // SET or UNSET
  context.eat_next_significant_token::<SnowflakeDialect>(); // TAG
  SnowflakeDialect::parse_identifier(context); // tag name
  if context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::Eq) {
    SnowflakeDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableTagAction);
}

/// [Dispatch handler] Parse Snowflake `ADD SEARCH OPTIMIZATION [ON ...]` / `DROP SEARCH OPTIMIZATION`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_search_optimization(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // ADD or DROP
  context.eat_next_significant_token::<SnowflakeDialect>(); // SEARCH
  context.eat_next_significant_token::<SnowflakeDialect>(); // OPTIMIZATION
  // Optional ON clause
  if context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::KeywordOn) {
    SnowflakeDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableSearchOptimizationAction);
}

/// [Dispatch handler] Parse Snowflake `ALTER TABLE t MODIFY COLUMN col COMMENT 'text'`
/// (wired via `extend_alter_column_actions`)
#[inline]
pub fn parse_snowflake_alter_column_comment(context: &mut ParserContext<'_>) {
  context.parse_alter_column_comment::<SnowflakeDialect>();
}

/// [Dispatch handler] Parse Snowflake `MODIFY COLUMN col SET MASKING POLICY name [USING (cols)]`
/// (wired via `extend_alter_column_actions`)
#[inline]
pub fn parse_snowflake_alter_column_set_masking_policy(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // SET
  context.eat_next_significant_token::<SnowflakeDialect>(); // MASKING
  context.expect::<SnowflakeDialect>(
    OreqlSyntaxKind::KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  SnowflakeDialect::parse_identifier(context); // policy name
  // Optional USING (col1, col2)
  if context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::KeywordUsing) {
    context.expect::<SnowflakeDialect>(
      OreqlSyntaxKind::LParen,
      OreqlDiagnosticKind::ExpectedToken { expected: "(" },
    );
    SnowflakeDialect::parse_identifier(context);
    while context.eat_if::<SnowflakeDialect>(OreqlSyntaxKind::Comma) {
      SnowflakeDialect::parse_identifier(context);
    }
    context.expect::<SnowflakeDialect>(
      OreqlSyntaxKind::RParen,
      OreqlDiagnosticKind::ExpectedToken { expected: ")" },
    );
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterColumnSetMaskingPolicy);
}

/// [Dispatch handler] Parse Snowflake `MODIFY COLUMN col UNSET MASKING POLICY`
/// (wired via `extend_alter_column_actions`)
#[inline]
pub fn parse_snowflake_alter_column_unset_masking_policy(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // UNSET
  context.eat_next_significant_token::<SnowflakeDialect>(); // MASKING
  context.expect::<SnowflakeDialect>(
    OreqlSyntaxKind::KeywordPolicy,
    OreqlDiagnosticKind::ExpectedToken { expected: "POLICY" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterColumnUnsetMaskingPolicy);
}

/// [Dispatch handler] Parse Snowflake `MODIFY CONSTRAINT name ENABLE|DISABLE`
/// (wired via `alter_table_actions`)
#[inline]
pub fn parse_snowflake_alter_table_modify_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<SnowflakeDialect>(OreqlSyntaxKind::KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<SnowflakeDialect>(); // MODIFY
  context.eat_next_significant_token::<SnowflakeDialect>(); // CONSTRAINT
  SnowflakeDialect::parse_identifier(context); // constraint name
  context.eat_next_significant_token::<SnowflakeDialect>(); // ENABLE or DISABLE
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableModifyConstraintAction);
}
