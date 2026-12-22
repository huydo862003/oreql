use super::*;

#[test]
fn tsql__commands__create_column_master_key__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE COLUMN MASTER KEY cmk1 WITH (KEY_STORE_PROVIDER_NAME = N'MSSQL_CERTIFICATE_STORE', KEY_PATH = N'CurrentUser/My/abc')",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordColumn "COLUMN")
  (Whitespace " ")
  (KeywordMaster "MASTER")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "cmk1")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "KEY_STORE_PROVIDER_NAME")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (NationalString "N'MSSQL_CERTIFICATE_STORE'")))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "KEY_PATH")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (NationalString "N'CurrentUser/My/abc'")))
    (RParen ")")))"#
  );
}
