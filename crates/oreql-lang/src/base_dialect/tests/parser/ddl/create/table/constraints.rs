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

#[test]
fn base__create_table__constraint_unique__should_parse() {
  assert_tree!(
    "CREATE TABLE products (id INT PRIMARY KEY, sku VARCHAR(50) UNIQUE NOT NULL, price DECIMAL DEFAULT 0)",
    r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (Identifier "products")
  (Whitespace " ")
  (LParen "(")
  (ColumnDefinition
    (Identifier "id")
    (DataType
      (Whitespace " ")
      (KeywordInt "INT"))
    (PrimaryKeyConstraint
      (Whitespace " ")
      (KeywordPrimaryKey "PRIMARY KEY")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "sku")
    (DataType
      (Whitespace " ")
      (KeywordVarchar "VARCHAR")
      (DataTypeParameter
        (LParen "(")
        (NumberLiteral
          (Number "50"))
        (RParen ")")))
    (UniqueConstraint
      (Whitespace " ")
      (KeywordUnique "UNIQUE"))
    (NotNullConstraint
      (Whitespace " ")
      (KeywordNot "NOT")
      (Whitespace " ")
      (KeywordNull "NULL")))
  (Comma ",")
  (ColumnDefinition
    (Whitespace " ")
    (Identifier "price")
    (DataType
      (Whitespace " ")
      (KeywordDecimal "DECIMAL"))
    (DefaultConstraint
      (Whitespace " ")
      (KeywordDefault "DEFAULT")
      (NumberLiteral
        (Whitespace " ")
        (Number "0"))))
  (RParen ")"))"#
  );
}
