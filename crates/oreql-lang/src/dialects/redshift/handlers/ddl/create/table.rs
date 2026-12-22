use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse Redshift column-level `ENCODE compression_type`
pub fn parse_redshift_encode_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordEncode));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // ENCODE
  RedshiftDialect::parse_identifier(context); // compression type (delta, lzo, az64, etc.)
  context
    .builder
    .finish_node(OreqlSyntaxKind::EncodeConstraint);
}

/// [Dispatch handler] Parse Redshift column-level `DISTKEY` marker
pub fn parse_redshift_distkey_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDistkey));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // DISTKEY
  context
    .builder
    .finish_node(OreqlSyntaxKind::DistKeyConstraint);
}

/// [Dispatch handler] Parse Redshift column-level `SORTKEY` marker
pub fn parse_redshift_sortkey_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordSortkey));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // SORTKEY
  context
    .builder
    .finish_node(OreqlSyntaxKind::SortKeyConstraint);
}

/// [Dispatch handler] Parse Redshift table-level `DISTKEY(col)`
pub fn parse_redshift_distkey_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDistkey));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // DISTKEY
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  RedshiftDialect::parse_identifier(context);
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::DistKeyProperty);
}

/// [Dispatch handler] Parse Redshift table-level `[COMPOUND | INTERLEAVED] SORTKEY(col, ...)`
pub fn parse_redshift_sortkey_property(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<RedshiftDialect>(),
    OreqlSyntaxKind::KeywordSortkey
      | OreqlSyntaxKind::KeywordCompound
      | OreqlSyntaxKind::KeywordInterleaved
  ));
  context.builder.start_node();
  // Optional COMPOUND or INTERLEAVED prefix
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordCompound);
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordInterleaved);
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordSortkey,
    OreqlDiagnosticKind::ExpectedToken {
      expected: "SORTKEY",
    },
  );
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::LParen,
    OreqlDiagnosticKind::ExpectedToken { expected: "(" },
  );
  RedshiftDialect::parse_identifier(context);
  while context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::Comma) {
    RedshiftDialect::parse_identifier(context);
  }
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::RParen,
    OreqlDiagnosticKind::ExpectedToken { expected: ")" },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::SortKeyProperty);
}

/// [Dispatch handler] Parse Redshift `DISTSTYLE {ALL | EVEN | KEY | NONE | AUTO}`
pub fn parse_redshift_diststyle_property(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDiststyle)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // DISTSTYLE
  RedshiftDialect::parse_identifier(context); // ALL | EVEN | KEY | NONE | AUTO
  context
    .builder
    .finish_node(OreqlSyntaxKind::DiststyleProperty);
}

/// [Dispatch handler] Parse Redshift `BACKUP {YES | NO}` table property (CREATE TABLE / CREATE VIEW post-body)
pub fn parse_redshift_backup_table_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordBackup));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // BACKUP
  RedshiftDialect::parse_identifier(context); // YES | NO
  context.builder.finish_node(OreqlSyntaxKind::BackupProperty);
}

/// [Dispatch handler] Parse Redshift `WITH [NO] SCHEMA BINDING` (CREATE VIEW post-body)
pub fn parse_redshift_schema_binding_clause(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordWith));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // WITH
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordNo); // optional NO
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordSchema,
    OreqlDiagnosticKind::ExpectedToken { expected: "SCHEMA" },
  );
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordBinding,
    OreqlDiagnosticKind::ExpectedToken {
      expected: "BINDING",
    },
  );
  context
    .builder
    .finish_node(OreqlSyntaxKind::SchemaBindingClause);
}

/// [Dispatch handler] Parse Redshift `CONNECTION LIMIT {n | UNLIMITED}` (ALTER/CREATE DATABASE, ALTER USER)
pub fn parse_redshift_connection_limit_property(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordConnection)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // CONNECTION
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordLimit,
    OreqlDiagnosticKind::ExpectedToken { expected: "LIMIT" },
  );
  RedshiftDialect::parse_expression(context); // n | UNLIMITED
  context
    .builder
    .finish_node(OreqlSyntaxKind::ConnectionLimitProperty);
}

/// [Dispatch handler] Parse Redshift `QUOTA {n TB | n GB | n MB | UNLIMITED}` (ALTER/CREATE SCHEMA)
pub fn parse_redshift_quota_property(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordQuota));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // QUOTA
  RedshiftDialect::parse_expression(context); // n | UNLIMITED
  // Optional unit: TB | GB | MB
  if matches!(
    context.next_significant_kind::<RedshiftDialect>(),
    OreqlSyntaxKind::Identifier
  ) {
    context.eat_next_significant_token::<RedshiftDialect>(); // TB | GB | MB
  }
  context.builder.finish_node(OreqlSyntaxKind::QuotaProperty);
}

/// [Dispatch handler] Parse `PARTITIONED BY (col type, ...)` for external tables
pub fn parse_redshift_partitioned_by_property(context: &mut ParserContext<'_>) {
  debug_assert!(matches!(
    context.next_significant_kind::<RedshiftDialect>(),
    OreqlSyntaxKind::KeywordPartitionBy
      | OreqlSyntaxKind::KeywordPartitionedBy
      | OreqlSyntaxKind::KeywordPartitionedByUnderscore
  ));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // PARTITIONED BY
  if context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::LParen) {
    while !matches!(
      context.next_significant_kind::<RedshiftDialect>(),
      OreqlSyntaxKind::RParen | OreqlSyntaxKind::Eof
    ) {
      context.parse_non_cta_column_definition::<RedshiftDialect>();
      if !context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::Comma) {
        break;
      }
    }
    context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::RParen);
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::PartitionByProperty);
}

/// [Dispatch handler] Parse `ROW FORMAT [SERDE 'class' [WITH SERDEPROPERTIES (...)]] [DELIMITED ...]` for external tables
pub fn parse_redshift_row_format_property(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(crate::OreqlSyntaxKind::KeywordRowFormat)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // ROW FORMAT
  while !context.is_at_statement_end::<RedshiftDialect>() {
    match context.next_significant_kind::<RedshiftDialect>() {
      crate::OreqlSyntaxKind::KeywordLocation
      | crate::OreqlSyntaxKind::KeywordStoredAs
      | crate::OreqlSyntaxKind::KeywordTable => break,
      _ => {
        context.eat_next_significant_token::<RedshiftDialect>();
      }
    }
  }
  context
    .builder
    .finish_node(crate::OreqlSyntaxKind::RowFormatProperty);
}
