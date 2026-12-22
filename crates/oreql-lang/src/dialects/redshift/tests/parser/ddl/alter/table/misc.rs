use super::*;

/// Redshift ALTER TABLE OWNER TO user
#[test]
fn redshift__alter_table__owner_to__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t OWNER TO admin",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterOwnerToClause
    (Whitespace " ")
    (KeywordOwner "OWNER")
    (Whitespace " ")
    (KeywordTo "TO")
    (Whitespace " ")
    (Identifier "admin")))"#
  );
}

/// Redshift ALTER TABLE ADD/DROP CONSTRAINT
#[test]
fn redshift__alter_table__add_drop_constraint__should_parse() {
  // ADD CONSTRAINT UNIQUE
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ADD CONSTRAINT uq UNIQUE (id)",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (KeywordAdd "ADD")
  (AlterTableAddConstraintClause
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "uq")
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE")
      (Whitespace " ")
      (LParen "(")
      (OrderedExpression
        (Identifier "id"))
      (RParen ")"))))"#
  );
  // DROP CONSTRAINT
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP CONSTRAINT uq",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropConstraintClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordConstraint "CONSTRAINT")
    (Whitespace " ")
    (Identifier "uq")))"#
  );
}

/// Redshift ALTER TABLE ... BACKUP YES/NO
#[test]
fn redshift__alter_table__backup__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t BACKUP YES",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableBackupClause
    (Whitespace " ")
    (KeywordBackup "BACKUP")
    (Whitespace " ")
    (Identifier "YES")))"#
  );
}

/// Redshift ALTER TABLE ... ROW LEVEL SECURITY ON/OFF
#[test]
fn redshift__alter_table__row_level_security__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ROW LEVEL SECURITY ON",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (RowLevelSecurityClause
    (Whitespace " ")
    (KeywordRow "ROW")
    (Whitespace " ")
    (KeywordLevel "LEVEL")
    (Whitespace " ")
    (KeywordSecurity "SECURITY")
    (Whitespace " ")
    (KeywordOn "ON")))"#
  );
}

/// Redshift ALTER TABLE ... ROW LEVEL SECURITY ON CONJUNCTION TYPE AND - ErrorNode (not yet implemented)
#[test]
fn redshift__alter_table__row_level_security_conjunction__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ROW LEVEL SECURITY ON CONJUNCTION TYPE AND",
    r#"(ErrorNode
  (Whitespace " ")
  (Identifier "CONJUNCTION")
  (Whitespace " ")
  (KeywordType "TYPE")
  (Whitespace " ")
  (KeywordAnd "AND"))"#
  );
}

/// Redshift ALTER TABLE ... ROW LEVEL SECURITY ON FOR DATASHARES - ErrorNode (not yet implemented)
#[test]
fn redshift__alter_table__row_level_security_for_datashares__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ROW LEVEL SECURITY ON FOR DATASHARES",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "DATASHARES"))"#
  );
}

/// Redshift ALTER TABLE ... MASKING ON FOR DATASHARES - ErrorNode (MASKING not yet registered as alter action)
#[test]
fn redshift__alter_table__masking_for_datashares__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t MASKING ON FOR DATASHARES",
    r#"(ErrorNode
  (Whitespace " ")
  (KeywordMasking "MASKING")
  (Whitespace " ")
  (KeywordOn "ON")
  (Whitespace " ")
  (KeywordFor "FOR")
  (Whitespace " ")
  (Identifier "DATASHARES"))"#
  );
}
