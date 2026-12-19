use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::PostgresDialect;

/// Parse `ALTER TABLE ... ATTACH PARTITION p_1 {DEFAULT | FOR VALUES ...}`
pub fn parse_alter_table_attach_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordAttach));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // ATTACH
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordPartition,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "PARTITION",
    },
  );
  PostgresDialect::parse_table_reference(context);
  if matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordDefault | OreqlSyntaxKind::KeywordFor
  ) {
    context.parse_table_partition_bound_property::<PostgresDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AttachPartitionClause);
}

/// Parse `ALTER TABLE ... RENAME CONSTRAINT old_name TO new_name`
pub fn parse_alter_table_rename_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordRename));
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // RENAME
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordConstraint,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONSTRAINT",
    },
  );
  PostgresDialect::parse_identifier(context);
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  PostgresDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::RenameConstraintClause);
}

/// Parse `ALTER TABLE ... VALIDATE CONSTRAINT name`
pub fn parse_alter_table_validate_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<PostgresDialect>(OreqlSyntaxKind::KeywordValidate)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<PostgresDialect>(); // VALIDATE
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordConstraint,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONSTRAINT",
    },
  );
  PostgresDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::ValidateConstraintClause);
}

/// Parse `ALTER TABLE ... [NO] {ENABLE|DISABLE|FORCE} ROW LEVEL SECURITY`
pub fn parse_alter_table_row_level_security(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_if::<PostgresDialect>(OreqlSyntaxKind::KeywordNo);
  if matches!(
    context.next_significant_kind::<PostgresDialect>(),
    OreqlSyntaxKind::KeywordEnable
      | OreqlSyntaxKind::KeywordDisable
      | OreqlSyntaxKind::KeywordForce
  ) {
    context.eat_next_significant_token::<PostgresDialect>();
  }
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordRow,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "ROW" },
  );
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordLevel,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "LEVEL" },
  );
  context.expect::<PostgresDialect>(
    OreqlSyntaxKind::KeywordSecurity,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "SECURITY",
    },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::RowLevelSecurityClause);
}
