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
