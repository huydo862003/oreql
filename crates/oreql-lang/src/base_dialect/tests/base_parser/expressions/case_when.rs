use super::*;

#[test]
fn base__case_when__simple_case__should_parse() {
  assert_expression!(
    "CASE x WHEN 1 THEN 'one' WHEN 2 THEN 'two' ELSE 'other' END",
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

#[test]
fn base__case_when__no_else__should_parse() {
  assert_expression!(
    "CASE WHEN flag THEN 1 END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (Identifier "flag")
    (Whitespace " ")
    (KeywordThen "THEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CASE WHEN IS NULL predicate - null handling in searched CASE
#[test]
fn base__case_when__with_is_null__should_parse() {
  assert_expression!(
    "CASE WHEN x IS NULL THEN 0 ELSE x END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (IsExpression
      (Whitespace " ")
      (Identifier "x")
      (Whitespace " ")
      (KeywordIs "IS")
      (NullLiteral
        (Whitespace " ")
        (KeywordNull "NULL")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (Whitespace " ")
    (Identifier "x"))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CASE searched expression
#[test]
fn base__case_when__case_searched_expression__should_parse() {
  assert_expression!(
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
/// CASE WHEN with comma-separated predicates - ISO SQL F263
#[test]
fn base__case_when__comma_separated_when_predicates__should_parse() {
  assert_expression!(
    "CASE x WHEN 1, 2 THEN 'low' WHEN 3 THEN 'mid' ELSE 'high' END",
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
    (Comma ",")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'low'")))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "3"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (StringLiteral
      (Whitespace " ")
      (String "'mid'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'high'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

/// CASE WHEN with three comma-separated values - ISO SQL F263
#[test]
fn base__case_when__three_comma_separated_when_predicates__should_parse() {
  assert_expression!(
    "CASE status WHEN 'a', 'b', 'c' THEN 1 ELSE 0 END",
    r#"(CaseExpression
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "status")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (StringLiteral
      (Whitespace " ")
      (String "'a'"))
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'b'"))
    (Comma ",")
    (StringLiteral
      (Whitespace " ")
      (String "'c'"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (NumberLiteral
      (Whitespace " ")
      (Number "0")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}
