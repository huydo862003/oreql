use crate::OreqlDiagnosticKind;
use crate::OreqlSyntaxKind;
use crate::base_dialect::{DialectParser, ParserContext};
use crate::dialects::RedshiftDialect;

/// [Dispatch handler] Parse Redshift `ALTER TABLE t BACKUP {NO|YES}`
pub fn parse_redshift_alter_table_backup(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordBackup));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // BACKUP
  context.eat_next_significant_token::<RedshiftDialect>(); // NO or YES
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableBackupClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ROW LEVEL SECURITY {ON|OFF}`
pub fn parse_redshift_alter_table_row_level_security(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordRow));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // ROW
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordLevel,
    OreqlDiagnosticKind::ExpectedToken { expected: "LEVEL" },
  );
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordSecurity,
    OreqlDiagnosticKind::ExpectedToken {
      expected: "SECURITY",
    },
  );
  context.eat_next_significant_token::<RedshiftDialect>(); // ON or OFF
  context
    .builder
    .finish_node(OreqlSyntaxKind::RowLevelSecurityClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t RENAME CONSTRAINT old TO new`
pub fn parse_redshift_alter_table_rename_constraint(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordRename));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // RENAME
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordConstraint,
    OreqlDiagnosticKind::ExpectedToken {
      expected: "CONSTRAINT",
    },
  );
  RedshiftDialect::parse_identifier(context); // old name
  context.expect::<RedshiftDialect>(
    OreqlSyntaxKind::KeywordTo,
    OreqlDiagnosticKind::ExpectedToken { expected: "TO" },
  );
  RedshiftDialect::parse_identifier(context); // new name
  context
    .builder
    .finish_node(OreqlSyntaxKind::RenameConstraintClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t APPEND FROM source`
pub fn parse_redshift_alter_table_append_from(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordAppend));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // APPEND
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordFrom);
  RedshiftDialect::parse_name_reference(context);
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableAppendFromClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ALTER DISTKEY col`
pub fn parse_redshift_alter_table_distkey(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDistkey));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // DISTKEY
  RedshiftDialect::parse_identifier(context); // column name
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDistKeyClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ALTER DISTSTYLE {ALL|EVEN|KEY col|AUTO}`
pub fn parse_redshift_alter_table_diststyle(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDiststyle)
  );
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // DISTSTYLE
  context.eat_next_significant_token::<RedshiftDialect>(); // ALL / EVEN / KEY / AUTO
  // If KEY, eat optional column name
  if context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordDistkey) {
    context.eat_next_significant_token::<RedshiftDialect>(); // DISTKEY
    RedshiftDialect::parse_identifier(context); // column
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableDistStyleClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ALTER SORTKEY (cols) | NONE | AUTO`
pub fn parse_redshift_alter_table_sortkey(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordSortkey));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // SORTKEY
  if context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::LParen) {
    // eat parenthesized column list
    let mut depth = 0usize;
    loop {
      match context.next_significant_kind::<RedshiftDialect>() {
        OreqlSyntaxKind::Eof
        | OreqlSyntaxKind::Semicolon
        | OreqlSyntaxKind::CustomStatementDelimiter => break,
        OreqlSyntaxKind::LParen => {
          depth += 1;
          context.eat_next_significant_token::<RedshiftDialect>();
        }
        OreqlSyntaxKind::RParen => {
          context.eat_next_significant_token::<RedshiftDialect>();
          if depth == 0 {
            break;
          }
          depth -= 1;
        }
        _ => {
          context.eat_next_significant_token::<RedshiftDialect>();
        }
      }
    }
  } else {
    // NONE or AUTO
    context.eat_next_significant_token::<RedshiftDialect>();
  }
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterTableSortKeyClause);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ALTER INTERLEAVED SORTKEY (cols)`
pub fn parse_redshift_alter_table_interleaved_sortkey(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordInterleaved)
  );
  context.eat_next_significant_token::<RedshiftDialect>(); // INTERLEAVED
  parse_redshift_alter_table_sortkey(context);
}

/// [Dispatch handler] Parse Redshift `ALTER TABLE t ALTER COMPOUND SORTKEY (cols)`
pub fn parse_redshift_alter_table_compound_sortkey(context: &mut ParserContext<'_>) {
  debug_assert!(
    context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordCompound)
  );
  context.eat_next_significant_token::<RedshiftDialect>(); // COMPOUND
  parse_redshift_alter_table_sortkey(context);
}

/// [Dispatch handler] Parse Redshift `ALTER COLUMN c ENCODE encoding`
pub fn parse_redshift_alter_column_encode(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordEncode));
  context.builder.start_node();
  context.eat_next_significant_token::<RedshiftDialect>(); // ENCODE
  RedshiftDialect::parse_expression(context); // encoding name
  context
    .builder
    .finish_node(OreqlSyntaxKind::AlterColumnEncodeClause);
}

/// [Dispatch handler] Parse Redshift `ALTER <object> OWNER TO role`
pub fn parse_redshift_owner_to(context: &mut ParserContext<'_>) {
  debug_assert!(context.is_at_significant_kind::<RedshiftDialect>(OreqlSyntaxKind::KeywordOwner));
  context.eat_next_significant_token::<RedshiftDialect>(); // OWNER
  context.eat_if::<RedshiftDialect>(OreqlSyntaxKind::KeywordTo);
  RedshiftDialect::parse_identifier(context);
}
