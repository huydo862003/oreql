use super::*;

/// DROP COLUMN IF EXISTS - ISO SQL guard clause
#[test]
fn base__alter_table__drop_column_if_exists__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN IF EXISTS old_col",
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
    (Identifier "old_col")))"#
  );
}

/// DROP COLUMN RESTRICT - ISO SQL referential action
#[test]
fn base__alter_table__drop_column_restrict__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN col RESTRICT",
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
    (Identifier "col")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordRestrict "RESTRICT"))))"#
  );
}

#[test]
fn base__alter_table__with_drop_column__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN col",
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
    (Identifier "col")))"#
  );
}

#[test]
fn base__alter_table__with_drop_column_cascade__should_parse() {
  assert_tree!(
    "ALTER TABLE t DROP COLUMN name CASCADE",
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
    (Identifier "name")
    (DropBehaviorClause
      (Whitespace " ")
      (KeywordCascade "CASCADE"))))"#
  );
}
