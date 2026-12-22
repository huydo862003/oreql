use super::*;

#[test]
fn tsql__commands__create_resource_pool__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE RESOURCE POOL rp_batch WITH (MAX_CPU_PERCENT = 50)",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordResource "RESOURCE")
  (Whitespace " ")
  (Identifier "POOL")
  (Whitespace " ")
  (Identifier "rp_batch")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "MAX_CPU_PERCENT")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "50")))
    (RParen ")")))"#
  );
}
