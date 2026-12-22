use super::*;

#[test]
fn oracle__case_when__searched__should_parse() {
  assert_expression!(
    OracleDialect,
    "CASE WHEN x > 0 THEN 'pos' ELSE 'neg' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'pos'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'neg'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn oracle__case_when__simple_with_else__should_parse() {
  assert_expression!(
    OracleDialect,
    "CASE status WHEN 1 THEN 'active' WHEN 2 THEN 'inactive' ELSE 'unknown' END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "status")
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
      (String "'active'")))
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
      (String "'inactive'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'unknown'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn oracle__case_when__simple__should_parse() {
  assert_expression!(
    OracleDialect,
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
