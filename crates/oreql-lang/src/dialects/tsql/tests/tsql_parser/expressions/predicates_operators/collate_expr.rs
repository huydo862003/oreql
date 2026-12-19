use super::*;

#[test]
fn tsql__expressions__collate__should_parse() {
  assert_expression!(
    TsqlDialect,
    "name COLLATE Latin1_General_CS_AS",
    r#"(BinaryExpression
  (Identifier "name")
  (Operator
    (Whitespace " ")
    (KeywordCollate "COLLATE"))
  (Whitespace " ")
  (Identifier "Latin1_General_CS_AS"))"#
  );
}
