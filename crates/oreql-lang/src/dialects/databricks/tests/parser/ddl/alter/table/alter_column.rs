use super::*;

/// Databricks ALTER TABLE t ALTER COLUMN col COMMENT 'text'
#[test]
fn databricks__alter_table__alter_column_comment__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN col COMMENT 'desc'",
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
    (Identifier "col")
    (AlterColumnComment
      (Whitespace " ")
      (KeywordComment "COMMENT")
      (StringLiteral
        (Whitespace " ")
        (String "'desc'")))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN col TYPE new_type
#[test]
fn databricks__alter_table__alter_column_type__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN col TYPE BIGINT",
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
    (Identifier "col")
    (AlterColumnType
      (Whitespace " ")
      (KeywordType "TYPE")
      (DataType
        (Whitespace " ")
        (KeywordBigint "BIGINT")))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN col SET DEFAULT val
#[test]
fn databricks__alter_table__alter_column_set_default__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN col SET DEFAULT 42",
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
    (Identifier "col")
    (AlterColumnSetDefault
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "42")))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN col FIRST
#[test]
fn databricks__alter_table__alter_column_position__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN col FIRST",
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
    (Identifier "col")
    (AlterColumnPosition
      (Whitespace " ")
      (KeywordFirst "FIRST"))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN c SET MASK policy (column masking)
#[test]
fn databricks__alter_table__alter_column_set_mask__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN name SET MASK mask_policy",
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
    (Identifier "name")
    (DatabricksAlterColumnSetMaskClause
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordMask "MASK")
      (Whitespace " ")
      (Identifier "mask_policy"))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN c DROP MASK
#[test]
fn databricks__alter_table__alter_column_drop_mask__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN name DROP MASK",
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
    (Identifier "name")
    (DatabricksAlterColumnDropMaskClause
      (Whitespace " ")
      (KeywordDrop "DROP")
      (Whitespace " ")
      (KeywordMask "MASK"))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN c SET TAGS ('key' = 'val')
#[test]
fn databricks__alter_table__alter_column_set_tags__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN name SET TAGS ('env' = 'prod')",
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
    (Identifier "name")
    (DatabricksAlterColumnSetTagsClause
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (KeywordTags "TAGS")
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (StringLiteral
          (String "'env'"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (StringLiteral
          (Whitespace " ")
          (String "'prod'")))
      (RParen ")"))))"#
  );
}

/// Databricks ALTER TABLE t ALTER COLUMN c UNSET TAGS ('key')
#[test]
fn databricks__alter_table__alter_column_unset_tags__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "ALTER TABLE t ALTER COLUMN name UNSET TAGS ('env')",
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
    (Identifier "name")
    (DatabricksAlterColumnUnsetTagsClause
      (Whitespace " ")
      (KeywordUnset "UNSET")
      (Whitespace " ")
      (KeywordTags "TAGS")
      (Whitespace " ")
      (LParen "(")
      (StringLiteral
        (String "'env'"))
      (RParen ")"))))"#
  );
}
