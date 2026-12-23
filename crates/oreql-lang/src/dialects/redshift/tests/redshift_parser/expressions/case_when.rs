use super::*;

#[test]
fn redshift__simple_case__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CASE status WHEN 1 THEN 'active' WHEN 0 THEN 'inactive' ELSE 'unknown' END",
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
      (Number "0"))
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
fn redshift__case_when__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CASE WHEN a > 0 THEN 'pos' ELSE 'neg' END",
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
fn redshift__case_when_no_else__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CASE WHEN a > 0 THEN 'pos' WHEN a < 0 THEN 'neg' END",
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
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'pos'")))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Lt "<"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'neg'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn redshift__nested_case__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CASE WHEN a > 0 THEN CASE WHEN b > 0 THEN 'both' ELSE 'a only' END ELSE 'none' END",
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
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (CaseExpression
      (Whitespace " ")
      (KeywordCase "CASE")
      (WhenClause
        (Whitespace " ")
        (KeywordWhen "WHEN")
        (BinaryExpression
          (Whitespace " ")
          (Identifier "b")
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
          (String "'both'")))
      (ElseClause
        (Whitespace " ")
        (KeywordElse "ELSE")
        (StringLiteral
          (Whitespace " ")
          (String "'a only'")))
      (Whitespace " ")
      (KeywordEnd "END")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'none'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn redshift__case_with_null__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CASE WHEN col IS NULL THEN 'missing' ELSE col END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (IsExpression
      (Whitespace " ")
      (Identifier "col")
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'missing'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (Whitespace " ")
    (Identifier "col"))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
