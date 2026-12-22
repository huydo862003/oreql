use super::*;

/// CASE WHEN expression with ELSE clause
#[test]
fn mysql__case_when__with_else__should_parse() {
  assert_expression!(
    MysqlDialect,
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
fn mysql__case_when__simple_with_multiple_when_clauses__should_parse() {
  assert_expression!(
    MysqlDialect,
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

#[test]
fn mysql__expression__simple_case__should_parse() {
  assert_expression!(
    MysqlDialect,
    "CASE x WHEN 1 THEN 'a' ELSE 'b' END",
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
      (String "'a'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'b'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
