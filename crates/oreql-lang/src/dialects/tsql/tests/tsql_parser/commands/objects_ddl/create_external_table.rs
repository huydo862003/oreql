use super::*;

#[test]
fn tsql__commands__create_external_table__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EXTERNAL TABLE dbo.ext_t (id INT) WITH (LOCATION = '/data/', DATA_SOURCE = my_ds)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "ext_t"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (DataType
    (Whitespace " ")
    (KeywordInt "INT"))
  (RParen ")")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordLocation "LOCATION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'/data/'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "DATA_SOURCE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "my_ds"))
    (RParen ")")))"#
  );
}
