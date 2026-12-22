use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::TsqlDialect;

/* Dispatch handlers */

pub(super) fn eat_tsql_optional_constraint_name(context: &mut ParserContext<'_>) {
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordConstraint) {
    TsqlDialect::parse_identifier(context);
  }
}

/// [Dispatch handler] Parse T-SQL `DEFAULT expr FOR col` table constraint
/// (wired via create table / alter table dispatch tables)
#[inline]
pub fn parse_tsql_table_default_constraint(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  eat_tsql_optional_constraint_name(context);
  context.eat_next_significant_token::<TsqlDialect>(); // DEFAULT
  TsqlDialect::parse_expression(context);
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordFor,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FOR" },
  );
  TsqlDialect::parse_identifier(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::DefaultConstraint);
}

/// [Dispatch handler] Parse T-SQL `ADD PERIOD FOR SYSTEM_TIME (col1, col2)` in ALTER TABLE
/// (wired via alter table dispatch table)
#[inline]
pub fn parse_tsql_period_for_system_time_add(context: &mut ParserContext<'_>) {
  context.eat_next_significant_token::<TsqlDialect>(); // ADD
  parse_tsql_period_for_system_time(context);
}

/// [Dispatch handler] Parse T-SQL `PERIOD FOR SYSTEM_TIME (col1, col2)` table constraint
/// (wired via create table / alter table dispatch tables)
#[inline]
pub fn parse_tsql_period_for_system_time(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // PERIOD
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordFor,
    crate::OreqlDiagnosticKind::ExpectedToken { expected: "FOR" },
  );
  context.expect::<TsqlDialect>(
    OreqlSyntaxKind::KeywordSystemTime,
    crate::OreqlDiagnosticKind::ExpectedToken {
      expected: "SYSTEM_TIME",
    },
  );
  context.parse_parenthesized_column_reference_list::<TsqlDialect>();
  context
    .builder
    .finish_node(OreqlSyntaxKind::PeriodForSystemTimeClause);
}

/// [Dispatch handler] Parse T-SQL `CHECK NOT FOR REPLICATION (expr)` table constraint
/// (wired via create table dispatch table)
#[inline]
pub fn parse_tsql_table_check_not_for_replication(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  eat_tsql_optional_constraint_name(context);
  context.eat_next_significant_token::<TsqlDialect>(); // CHECK
  context.eat_next_significant_token::<TsqlDialect>(); // NOT
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  context.eat_next_significant_token::<TsqlDialect>(); // REPLICATION
  context.parse_parenthesized_expression_list::<TsqlDialect>();
  context
    .builder
    .finish_node(OreqlSyntaxKind::CheckConstraint);
}

/// [Dispatch handler] Parse T-SQL `PRIMARY KEY CLUSTERED|NONCLUSTERED [(cols)]`
/// (wired via create table / alter table dispatch tables)
#[inline]
pub fn parse_tsql_clustered_pk(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  eat_tsql_optional_constraint_name(context);
  context.eat_next_significant_token::<TsqlDialect>(); // PRIMARY KEY
  context.eat_next_significant_token::<TsqlDialect>(); // CLUSTERED | NONCLUSTERED
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_column_reference_list::<TsqlDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PrimaryKeyConstraint);
}

/// [Dispatch handler] Parse T-SQL inline `INDEX ix_name [CLUSTERED|NONCLUSTERED] (cols)`
/// (wired via create table dispatch table)
#[inline]
pub fn parse_tsql_inline_index(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // INDEX
  TsqlDialect::parse_identifier(context);
  if matches!(
    context.next_significant_kind::<TsqlDialect>(),
    OreqlSyntaxKind::KeywordClustered | OreqlSyntaxKind::KeywordNonclustered
  ) {
    context.eat_next_significant_token::<TsqlDialect>();
  }
  // Optional HASH or other index type modifier (not registered as keyword in TSQL)
  context.eat_if::<TsqlDialect>(OreqlSyntaxKind::Identifier);
  context.parse_parenthesized_column_reference_list::<TsqlDialect>();
  // Optional WITH (...) index options (e.g. BUCKET_COUNT)
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    context.eat_next_significant_token::<TsqlDialect>(); // WITH
    if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::LParen) {
      let mut depth = 1usize;
      while depth > 0
        && !matches!(
          context.next_significant_kind::<TsqlDialect>(),
          OreqlSyntaxKind::Eof
        )
      {
        let kind = context.next_significant_kind::<TsqlDialect>();
        if kind == OreqlSyntaxKind::LParen {
          depth += 1;
        } else if kind == OreqlSyntaxKind::RParen {
          depth -= 1;
        }
        context.eat_next_significant_token::<TsqlDialect>();
      }
    }
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::InlineIndexDefinition);
}

/// [Dispatch handler] Parse T-SQL column `FOREIGN KEY REFERENCES ...`
/// (wired via create table column constraint dispatch)
#[inline]
pub fn parse_tsql_column_fk(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // FOREIGN KEY
  context.parse_references_constraint::<TsqlDialect>(Some(
    &TsqlDialect::parser_config().constraint_modifiers,
  ));
  context
    .builder
    .finish_node(OreqlSyntaxKind::ForeignKeyConstraint);
}

/// [Dispatch handler] Parse T-SQL `NOT FOR REPLICATION` constraint modifier
/// (wired via constraint_modifiers in TSQL parser config)
#[inline]
pub fn parse_tsql_not_for_replication(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // NOT
  context.eat_next_significant_token::<TsqlDialect>(); // FOR
  context.eat_next_significant_token::<TsqlDialect>(); // REPLICATION
  context
    .builder
    .finish_node(OreqlSyntaxKind::NotForReplicationClause);
}

/// [Dispatch handler] Parse T-SQL column `MASKED WITH (FUNCTION = '...')`
/// (wired via create table column constraint dispatch)
#[inline]
pub fn parse_tsql_column_masked(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // MASKED
  if context.eat_if::<TsqlDialect>(OreqlSyntaxKind::KeywordWith) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::MaskedConstraint);
}

/// [Dispatch handler] Parse T-SQL `ON [PRIMARY]` or `TEXTIMAGE_ON [PRIMARY]` table property
/// (wired via create table dispatch table)
#[inline]
pub fn parse_tsql_table_on_filegroup(context: &mut ParserContext<'_>) {
  context.builder.start_node();
  context.eat_next_significant_token::<TsqlDialect>(); // ON | TEXTIMAGE_ON
  TsqlDialect::parse_identifier(context);
  if context.is_at_significant_kind::<TsqlDialect>(OreqlSyntaxKind::LParen) {
    context.parse_parenthesized_expression_list::<TsqlDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::FilegroupProperty);
}
