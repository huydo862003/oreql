use super::*;

/// CASE WHEN expression with ELSE clause
#[test]
fn case_when_with_else() {
  assert_expression!(
    SqliteDialect,
    "CASE WHEN a = 1 THEN 'one' ELSE 'other' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (ColumnReference
        (Whitespace " ")
        (Identifier "a"))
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
fn simple_case_expression() {
  assert_expression!(
    SqliteDialect,
    "CASE x WHEN 1 THEN 'one' WHEN 2 THEN 'two' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (ColumnReference
    (Whitespace " ")
    (Identifier "x"))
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
