use super::*;

#[test]
fn tsql__expressions__next_value_for__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NEXT VALUE FOR dbo.seq_id",
    r#"(NextValueForExpression
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordValue "VALUE")
  (Whitespace " ")
  (KeywordFor "FOR")
  (TableReference
    (Whitespace " ")
    (Identifier "dbo")
    (Dot ".")
    (Identifier "seq_id")))"#
  );
}
