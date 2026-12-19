use super::*;

#[test]
fn tsql__commands__create_workload_group__should_parse() {
  assert_tree!(
    TsqlDialect,
    "CREATE WORKLOAD GROUP wg_adhoc WITH (MAX_DOP = 4) USING [default]",
    r#"(CreateObjectStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordWorkload "WORKLOAD")
  (Whitespace " ")
  (Identifier "GROUP")
  (Whitespace " ")
  (Identifier "wg_adhoc")
  (WithProperty
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (LParen "(")
    (BinaryExpression
      (Identifier "MAX_DOP")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "4")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (Whitespace " ")
  (Identifier "[default]"))"#
  );
}
