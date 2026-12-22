use super::*;

/// ALTER TABLE ADD COLUMN with explicit COLUMN keyword
#[test]
fn postgres__alter_table__add_column__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ADD COLUMN c INTEGER",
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
        (KeywordInteger "INTEGER")))))"#
  );
}

#[test]
fn postgres__alter_table__add_column__not_null__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ADD COLUMN a INTEGER NOT NULL",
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
        (KeywordInteger "INTEGER"))
      (NotNullConstraint
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordNull "NULL")))))"#
  );
}

#[test]
fn postgres__alter_table__add_column__with_default__should_parse() {
  assert_tree!(
    PostgresDialect,
    "ALTER TABLE t ADD COLUMN a TEXT DEFAULT NULL",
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
        (KeywordText "TEXT"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (NullLiteral
          (Whitespace " ")
          (KeywordNull "NULL"))))))"#
  );
}
