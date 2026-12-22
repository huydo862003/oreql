use super::*;

#[test]
fn tsql__commands__create_asymmetric_key__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ASYMMETRIC KEY ak1 WITH ALGORITHM = RSA_2048",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAsymmetric "ASYMMETRIC")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "ak1")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "ALGORITHM")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (Whitespace " ")
      (Identifier "RSA_2048"))))"#
  );
}

#[test]
fn tsql__commands__security__create_asymmetric_key__alt2__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE ASYMMETRIC KEY ak3 FROM FILE = '/keys/ak3.pvk'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordAsymmetric "ASYMMETRIC")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "ak3")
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
      (String "'/keys/ak3.pvk'"))))"#
  );
}
