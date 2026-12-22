use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... WITH {CHECK | NOCHECK} {CHECK | NOCHECK | ADD} ...`
#[inline]
pub fn parse_tsql_alter_table_with_action(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // WITH
  if matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordCheck | OreqlSyntaxKind::KeywordNocheck
  ) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordAdd) {
    context.parse_alter_table_add_constraint::<TsqlDialect>(
      &TsqlDialect::parser_config().table_constraints,
    );
  } else if matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordCheck | OreqlSyntaxKind::KeywordNocheck
  ) {
    context.eat_next_significant_token::<TsqlDialect>(); // CHECK | NOCHECK
    context.expect::<TsqlDialect>(
      OreqlSyntaxKind::KeywordConstraint,
      crate::OreqlDiagnosticKind::ExpectedToken {
        expected: "CONSTRAINT",
      },
    );
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
      context.eat_next_significant_token::<TsqlDialect>();
    } else {
      TsqlDialect::parse_identifier(context);
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TsqlAlterWithCheckClause);
}

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... NOCHECK CONSTRAINT {name | ALL}`
#[inline]
pub fn parse_tsql_alter_table_nocheck(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // NOCHECK
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordConstraint,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "CONSTRAINT",
    },
  );
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
    context.eat_next_significant_token::<TsqlDialect>();
  } else {
    TsqlDialect::parse_identifier(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TsqlAlterNocheckConstraintClause);
}

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... {ENABLE | DISABLE} {TRIGGER name|ALL | CHANGE_TRACKING [WITH (...)]}`
#[inline]
pub fn parse_tsql_alter_table_enable_disable(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // ENABLE | DISABLE
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordTrigger) {
    if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordAll) {
      context.eat_next_significant_token::<TsqlDialect>();
    } else {
      TsqlDialect::parse_identifier(context);
    }
  } else {
    TsqlDialect::parse_identifier(context); // CHANGE_TRACKING
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
      context.parse_parenthesized_expression_list::<TsqlDialect>();
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TsqlAlterEnableDisableClause);
}

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... SWITCH [PARTITION expr] TO table_ref [PARTITION expr]`
#[inline]
pub fn parse_tsql_alter_table_switch(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // SWITCH
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordPartition) {
    TsqlDialect::parse_expression(context);
  }
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordTo,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  TsqlDialect::parse_name_reference(context);
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordPartition) {
    TsqlDialect::parse_expression(context);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TsqlAlterSwitchPartitionClause);
}

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... REBUILD [PARTITION = ...] [WITH (...)]`
#[inline]
pub fn parse_tsql_alter_table_rebuild(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // REBUILD
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::TsqlAlterRebuildClause);
}

/// [Dispatch handler] Parse T-SQL `ALTER TABLE ... SET (SYSTEM_VERSIONING = ...)`
#[inline]
pub fn parse_tsql_alter_table_set_parens(context: &mut ParserContext<'_>) {
  context.parse_parenthesized_expression_list::<TsqlDialect>();
}

/// [Dispatch handler] Parse T-SQL `ALTER COLUMN col ADD|DROP SPARSE|MASKED [WITH (...)]`
#[inline]
pub fn parse_tsql_alter_column_add_drop(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // ADD | DROP
  context.eat_next_significant_token::<TsqlDialect>(); // SPARSE | MASKED
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
}

/// [Backbone hook] T-SQL ALTER COLUMN: bare type change without SET/DROP keywords
pub fn parse_alter_column_action(context: &mut ParserContext<'_>) {
  let config = TsqlDialect::parser_config();
  if config
    .alter_column_actions
    .match_prefix::<TsqlDialect>(context)
    .is_none()
  {
    let next = context.next_significant_kind::<TsqlDialect>();
    if config.data_type_keywords.contains(next) || next == OreqlSyntaxKind::Identifier {
      context.parse_alter_column_bare_type::<TsqlDialect>();
      return;
    }
  }
  context.parse_alter_column_action::<TsqlDialect>(&config.alter_column_actions);
}
