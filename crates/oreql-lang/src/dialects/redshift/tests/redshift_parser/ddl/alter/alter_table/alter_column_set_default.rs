use super::*;

#[test]
fn redshift__alter_table__alter_column_set_default_number__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN c SET DEFAULT 0",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))))"#
  );
}

#[test]
fn redshift__alter_table__alter_column_set_default_string__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN status SET DEFAULT 'active'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "status")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (StringLiteral
        (Whitespace " ")
        (String "'active'")))))"#
  );
}

#[test]
fn redshift__alter_table__alter_column_drop_default__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "ALTER TABLE t ALTER COLUMN c DROP DEFAULT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAlterColumnClause
    (Whitespace " ")
    (KeywordAlter "ALTER")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (Whitespace " ")
    (Identifier "c")
    (AlterColumnDropDefault
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordDefault "DEFAULT"))))"#
  );
}
