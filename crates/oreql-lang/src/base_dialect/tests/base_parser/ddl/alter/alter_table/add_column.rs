use super::*;

#[test]
fn base__alter_table__with_add_column_keyword__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN name VARCHAR(255)",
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
      (Identifier "name")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "255"))
          (RParen ")"))))))"#
  );
}

#[test]
fn base__alter_table__with_add_implicit_column__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD col INT",
    r#"(AlterTableStatement
  (KeywordAlter "ALTER")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (AlterTableAddColumnClause
    (Whitespace " ")
    (KeywordAdd "ADD")
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

/// ADD COLUMN with IF NOT EXISTS guard - high consensus across Postgres, DuckDB, MySQL
#[test]
fn base__alter_table__add_column_if_not_exists__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN IF NOT EXISTS col INT",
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
    (IfNotExistsClause
      (Whitespace " ")
      (KeywordIf "IF")
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordExists "EXISTS"))
    (ColumnDefinition
      (Whitespace " ")
      (Identifier "col")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT")))))"#
  );
}

/// ADD COLUMN with NOT NULL and DEFAULT inline constraints
#[test]
fn base__alter_table__add_column_with_constraints__should_parse() {
  assert_tree!(
    "ALTER TABLE t ADD COLUMN status VARCHAR(20) NOT NULL DEFAULT 'active'",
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
      (Identifier "status")
      (DataType
        (Whitespace " ")
        (KeywordVarchar "VARCHAR")
        (DataTypeParameter
          (LParen "(")
          (NumberLiteral
            (Number "20"))
          (RParen ")")))
      (NotNullConstraint
        (Whitespace " ")
        (KeywordNot "NOT")
        (Whitespace " ")
        (KeywordNull "NULL"))
      (DefaultConstraint
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (StringLiteral
          (Whitespace " ")
          (String "'active'"))))))"#
  );
}
