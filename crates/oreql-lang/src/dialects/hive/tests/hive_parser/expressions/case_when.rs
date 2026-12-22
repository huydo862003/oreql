use super::*;

#[test]
fn hive__case_when__simple_form__should_parse() {
  assert_expression!(
    HiveDialect,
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
fn hive__case_when__no_else__should_parse() {
  assert_expression!(
    HiveDialect,
    "CASE WHEN flag = 1 THEN 'yes' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "flag")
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
      (String "'yes'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn hive__expression__simple_case__should_parse() {
  assert_expression!(
    HiveDialect,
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
