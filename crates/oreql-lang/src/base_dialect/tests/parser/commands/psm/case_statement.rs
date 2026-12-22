use super::*;

/// CASE ... WHEN ... THEN stmts END CASE - ISO SQL PSM searched case statement
#[test]
fn base__psm__case_statement_searched__should_parse() {
  assert_tree!(
    "CASE WHEN x > 0 THEN SELECT 1; ELSE SELECT 0; END CASE",
    r#"(CaseStatement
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
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordElse "ELSE")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "0")))))
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordCase "CASE"))"#
  );
}

/// CASE val WHEN ... THEN stmts END CASE - ISO SQL PSM simple case statement
#[test]
fn base__psm__case_statement_simple__should_parse() {
  assert_tree!(
    "CASE status WHEN 1 THEN SELECT 'active'; WHEN 2 THEN SELECT 'inactive'; END CASE",
    r#"(CaseStatement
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
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (StringLiteral
            (Whitespace " ")
            (String "'active'")))))
    (Semicolon ";"))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "2"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (StringLiteral
            (Whitespace " ")
            (String "'inactive'")))))
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordCase "CASE"))"#
  );
}

#[test]
fn base__psm__case_other__should_parse() {
  assert_tree!(
    "CASE status WHEN 'A' THEN SET result = 1; WHEN 'B' THEN SET result = 2; END CASE",
    r#"(CaseStatement
  (KeywordCase "CASE")
  (Whitespace " ")
  (Identifier "status")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (StringLiteral
      (Whitespace " ")
      (String "'A'"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (SetStatement
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (Identifier "result")
      (Whitespace " ")
      (Eq "=")
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Semicolon ";"))
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (StringLiteral
      (Whitespace " ")
      (String "'B'"))
    (Whitespace " ")
    (KeywordThen "THEN")
    (SetStatement
      (Whitespace " ")
      (KeywordSet "SET")
      (Whitespace " ")
      (Identifier "result")
      (Whitespace " ")
      (Eq "=")
      (NumberLiteral
        (Whitespace " ")
        (Number "2")))
    (Semicolon ";"))
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordCase "CASE"))"#
  );
}
