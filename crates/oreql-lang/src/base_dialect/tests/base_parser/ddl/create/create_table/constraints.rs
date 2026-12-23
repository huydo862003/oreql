use super::*;

/// UNIQUE NULLS NOT DISTINCT - SQL:2023 F292
#[test]
fn base__create_table__unique_nulls_not_distinct__should_parse() {
  assert_tree!(
    "CREATE TABLE t (email TEXT, UNIQUE NULLS NOT DISTINCT (email))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "email")
    (DataType
      (Whitespace " ")
      (KeywordText "TEXT")))
  (Comma ",")
  (UniqueConstraint
    (Whitespace " ")
    (KeywordUnique "UNIQUE")
    (Whitespace " ")
    (KeywordNulls "NULLS")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordDistinct "DISTINCT")
    (Whitespace " ")
    (LParen "(")
    (OrderedExpression
      (Identifier "email"))
    (RParen ")"))
  (RParen ")"))"#
  );
}

/// JSON column with DEFAULT and IS JSON CHECK - SQL:2023 T801 JSON type
#[test]
fn base__create_table__json_column_default_and_check__should_parse() {
  assert_tree!(
    "CREATE TABLE t (data JSON DEFAULT JSON('{}') CHECK (data IS JSON))",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "t")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (KeywordData "data")
    (DataType
      (Whitespace " ")
      (KeywordJson "JSON"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (CallExpression
        (Whitespace " ")
        (KeywordJson "JSON")
        (LParen "(")
        (StringLiteral
          (String "'{}'"))
        (RParen ")")))
    (CheckConstraint
      (Whitespace " ")
      (KeywordCheck "CHECK")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (IsJsonExpression
          (KeywordData "data")
          (Whitespace " ")
          (KeywordIs "IS")
          (Whitespace " ")
          (KeywordJson "JSON"))
        (RParen ")"))))
  (RParen ")"))"#
  );
}
