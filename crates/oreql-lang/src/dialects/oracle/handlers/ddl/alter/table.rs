use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::OracleDialect;

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... MODIFY (col type [constraints], ...)`
#[inline]
pub fn parse_oracle_alter_table_modify(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MODIFY
  if context.eat_if::<OracleDialect>(OreqlSyntaxKind::LParen) {
    if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
      OracleDialect::parse_non_cta_column_definition(context);
      while context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        OracleDialect::parse_non_cta_column_definition(context);
      }
    }
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::RParen);
  } else {
    OracleDialect::parse_non_cta_column_definition(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleAlterModifyClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... ADD (col1 type, col2 type, ...)`
#[inline]
pub fn parse_oracle_alter_table_add_parens(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordAdd));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ADD
  context.eat_next_significant_token::<OracleDialect>(); // (
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
    loop {
      OracleDialect::parse_cta_column_definition(context);
      if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableAddColumnClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DROP (col1, col2, ...)`
#[inline]
pub fn parse_oracle_alter_table_drop_parens(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  context.eat_next_significant_token::<OracleDialect>(); // (
  if !context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::RParen) {
    loop {
      OracleDialect::parse_identifier(context);
      if !context.eat_if::<OracleDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
  }
  context.expect::<OracleDialect>(
    OreqlSyntaxKind::RParen,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDropColumnClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DROP COLUMN col [CASCADE CONSTRAINTS]`
/// Also dispatches to `DROP UNUSED COLUMNS` and `DROP PARTITION name`
#[inline]
pub fn parse_oracle_alter_table_drop_column(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDrop));
  // Check for DROP UNUSED COLUMNS (UNUSED tokenizes as Identifier)
  // DROP PARTITION is handled by [KeywordDrop, KeywordPartition] dispatch entry
  {
    let token = context.peek_nth_significant_token::<OracleDialect>(1);
    let is_unused = if token.kind == OreqlSyntaxKind::Identifier {
      let start = token.string.start_byte_offset as usize;
      let end = token.string.end_byte_offset as usize;
      let _ = token;
      context
        .source_bytes()
        .get(start..end)
        .map(|s| s.eq_ignore_ascii_case(b"UNUSED"))
        .unwrap_or(false)
    } else {
      let _ = token;
      false
    };
    if is_unused {
      parse_oracle_alter_table_drop_unused(context);
      return;
    }
  }
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordColumn); // optional COLUMN
  if context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordIf) {
    context.parse_if_exists_clause::<OracleDialect>();
  }
  OracleDialect::parse_identifier(context);
  // Optional CASCADE [CONSTRAINTS] or RESTRICT
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
  ) {
    context.parse_drop_behavior_clause::<OracleDialect>();
    // Oracle-specific: CASCADE CONSTRAINTS (eat the extra CONSTRAINTS keyword)
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraints);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDropColumnClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DROP PARTITION name`
#[inline]
pub fn parse_oracle_alter_table_drop_partition(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  context.eat_next_significant_token::<OracleDialect>(); // PARTITION
  OracleDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleDropPartitionClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... MODIFY CONSTRAINT name ENABLE|DISABLE`
#[inline]
pub fn parse_oracle_alter_table_modify_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordModify));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // MODIFY
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
  // ENABLE or DISABLE
  match context.next_significant_kind::<OracleDialect>() {
    OreqlSyntaxKind::KeywordEnable => {
      context.eat_next_significant_token::<OracleDialect>();
    }
    OreqlSyntaxKind::KeywordDisable => {
      context.eat_next_significant_token::<OracleDialect>();
    }
    _ => {}
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleModifyConstraintClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... SET UNUSED [COLUMN] col [CASCADE CONSTRAINTS]`
#[inline]
pub fn parse_oracle_alter_table_set_unused(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordSet));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // SET
  context.eat_next_significant_token::<OracleDialect>(); // UNUSED
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordColumn);
  OracleDialect::parse_identifier(context);
  if matches!(
    context.next_significant_kind::<OracleDialect>(),
    OreqlSyntaxKind::KeywordCascade | OreqlSyntaxKind::KeywordRestrict
  ) {
    context.parse_drop_behavior_clause::<OracleDialect>();
    context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraints);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleSetUnusedClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DROP UNUSED COLUMNS`
#[inline]
pub fn parse_oracle_alter_table_drop_unused(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<OracleDialect>(OreqlSyntaxKind::KeywordDrop));
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DROP
  context.eat_next_significant_token::<OracleDialect>(); // UNUSED
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordColumns);
  context
    .builder
    .finish_node(OreqlSyntaxKind::OracleDropUnusedColumnsClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... ENABLE [CONSTRAINT] name`
#[inline]
pub fn parse_oracle_enable_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // ENABLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterEnableConstraintClause);
}

/// [Dispatch handler] Parse Oracle `ALTER TABLE ... DISABLE [CONSTRAINT] name`
#[inline]
pub fn parse_oracle_disable_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<OracleDialect>(); // DISABLE
  context.eat_if::<OracleDialect>(OreqlSyntaxKind::KeywordConstraint);
  context.builder.start_node();
  OracleDialect::parse_identifier(context);
  context.builder.finish_node(OreqlSyntaxKind::ConstraintName);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterDisableConstraintClause);
}
