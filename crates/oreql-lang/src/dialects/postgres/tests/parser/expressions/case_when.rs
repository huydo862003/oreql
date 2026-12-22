use super::*;

#[test]
fn postgres__case_when__multi_else__should_parse() {
  assert_expression!(
    PostgresDialect,
    "CASE x WHEN 1 THEN a WHEN 2 THEN b ELSE c END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "x")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (Identifier "a"))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (Identifier "b"))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (Whitespace " ")
    (Identifier "c"))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
