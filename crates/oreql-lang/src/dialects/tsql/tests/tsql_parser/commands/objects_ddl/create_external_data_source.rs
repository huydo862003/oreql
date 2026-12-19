use super::*;

#[test]
fn tsql__commands__create_external_data_source__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE EXTERNAL DATA SOURCE my_ds WITH (TYPE = BLOB_STORAGE, LOCATION = 'https://acct.blob.core.windows.net/c')",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordExternal "EXTERNAL")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordSource "SOURCE")
  (Whitespace " ")
  (Identifier "my_ds")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (KeywordType "TYPE")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "BLOB_STORAGE"))
    (Comma ",")
    (BinaryExpression
      (Whitespace " ")
      (KeywordLocation "LOCATION")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'https://acct.blob.core.windows.net/c'")))
    (RParen ")")))"#
  );
}
