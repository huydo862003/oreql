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
