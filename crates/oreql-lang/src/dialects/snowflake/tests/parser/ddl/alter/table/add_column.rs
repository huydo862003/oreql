use super::*;

/// Snowflake `ALTER TABLE t ADD COLUMN c VARCHAR DEFAULT 'x'`
#[test]
fn snowflake__ddl__alter_table__add_column_with_default__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ADD COLUMN c VARCHAR DEFAULT 'x'",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (StringLiteral
          (Whitespace " ")
          (String "'x'"))))))"#
  );
}

#[test]
fn snowflake__alter_table__add_column__should_parse() {
  assert_tree!(
    SnowflakeDialect,
    "ALTER TABLE t ADD COLUMN a INTEGER",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (Whitespace " ")
    (KeywordColumn "COLUMN")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "a")
      (DataType
        (Whitespace " ")
        (KeywordInteger "INTEGER")))))"#
  );
}
