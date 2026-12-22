use super::*;

#[test]
fn tsql__commands__create_external_file_format__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EXTERNAL FILE FORMAT my_parquet WITH (FORMAT_TYPE = PARQUET)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "my_parquet")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FORMAT_TYPE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "PARQUET"))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__commands__objects_ddl__create_external_file_format__alt__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EXTERNAL FILE FORMAT csv_fmt WITH (FORMAT_TYPE = DELIMITEDTEXT, FORMAT_OPTIONS (FIELD_TERMINATOR = ',', FIRST_ROW = 2))",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordFile "FILE")
  (Whitespace " ")
  (KeywordFormat "FORMAT")
  (Whitespace " ")
  (Identifier "csv_fmt")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FORMAT_TYPE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "DELIMITEDTEXT"))
    (Comma ",")
    (Whitespace " ")
    (Identifier "FORMAT_OPTIONS")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "FIELD_TERMINATOR")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "','")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "FIRST_ROW")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))
    (RParen ")")
    (RParen ")")))"#
  );
}
