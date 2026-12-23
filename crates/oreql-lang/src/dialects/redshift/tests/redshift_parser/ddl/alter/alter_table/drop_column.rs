use super::*;

#[test]
fn redshift__alter_table__drop_column__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP COLUMN email",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "email")))"#
  );
}

#[test]
fn redshift__alter_table__drop_column_if_exists__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP COLUMN IF EXISTS email",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (IfExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (Whitespace " ")
    (Identifier "email")))"#
  );
}

#[test]
fn redshift__alter_table__drop_column_cascade__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP COLUMN email CASCADE",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "email")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

#[test]
fn redshift__alter_table__drop_column_restrict__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t DROP COLUMN email RESTRICT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableDropColumnClause
    (Whitespace " ")
    (KeywordDrop "DROP")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "email")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordRestrict "RESTRICT"))))"#
  );
}
