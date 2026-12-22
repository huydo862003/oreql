use super::*;

/// ALTER TABLE DROP COLUMN
#[test]
fn postgres__alter_table__drop_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP COLUMN c",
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
    (Identifier "c")))"#
  );
}

#[test]
fn postgres__alter_table__drop_column__cascade__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP COLUMN a CASCADE",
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
    (Identifier "a")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}

#[test]
fn postgres__alter_table__drop_column__if_exists__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t DROP COLUMN IF EXISTS a",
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
    (Identifier "a")))"#
  );
}
