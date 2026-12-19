use super::*;

#[test]
fn tsql__commands__create_cryptographic_provider__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CRYPTOGRAPHIC PROVIDER my_ekm FROM FILE = 'C:\\ekm.dll'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCryptographic "CRYPTOGRAPHIC")
  (Whitespace " ")
  (Identifier "PROVIDER")
  (Whitespace " ")
  (Identifier "my_ekm")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (BinaryExpression
    (Whitespace " ")
    (KeywordFile "FILE")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (StringLiteral
      (Whitespace " ")
      (String "'C:\\ekm.dll'"))))"#
  );
}
