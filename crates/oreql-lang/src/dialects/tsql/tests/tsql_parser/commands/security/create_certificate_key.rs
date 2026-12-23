use super::*;

#[test]
fn tsql__commands__create_certificate__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE CERTIFICATE MyCert WITH SUBJECT = 'My Cert'",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordCertificate "CERTIFICATE")
  (Whitespace " ")
  (Identifier "MyCert")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "SUBJECT")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (StringLiteral
        (Whitespace " ")
        (String "'My Cert'")))))"#
  );
}

#[test]
fn tsql__commands__open_symmetric_key__should_parse() {
  assert_tree!(
    TsqlDialect,
    "OPEN SYMMETRIC KEY MyKey DECRYPTION BY CERTIFICATE MyCert",
    r#"(OpenStatement
  (KeywordOpen "OPEN")
  (Whitespace " ")
  (KeywordSymmetric "SYMMETRIC")
  (Whitespace " ")
  (KeywordKey "KEY")
  (Whitespace " ")
  (Identifier "MyKey")
  (Whitespace " ")
  (Identifier "DECRYPTION")
  (Whitespace " ")
  (KeywordBy "BY")
  (Whitespace " ")
  (KeywordCertificate "CERTIFICATE")
  (Whitespace " ")
  (Identifier "MyCert"))"#
  );
}
