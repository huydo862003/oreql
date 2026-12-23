use super::*;

/// CASE WHEN expression with ELSE clause
#[test]
fn sqlite__case_when_with_else__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CASE WHEN a = 1 THEN 'one' ELSE 'other' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'one'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'other'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// Simple CASE form with operand and multiple WHEN clauses
#[test]
fn sqlite__simple_case_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "CASE x WHEN 1 THEN 'one' WHEN 2 THEN 'two' END",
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
    (StringLiteral
      (Whitespace " ")
      (String "'one'")))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'two'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
