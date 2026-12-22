use super::*;

/// Spark IF THEN END IF
#[test]
fn spark__if_then_end_if__should_parse() {
  assert_tree!(
    SparkDialect,
    "IF 1=1 THEN SELECT 1; END IF",
    r#"(IfThenStatement
  (KeywordIf "IF")
  (BinaryExpression
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Operator
      (Eq "="))
    (NumberLiteral
      (Number "1")))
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
  (Semicolon ";")
  (Whitespace " ")
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordIf "IF"))"#
  );
}

/// Spark CASE WHEN END CASE searched case statement
#[test]
fn spark__case_when_end_case__should_parse() {
  assert_tree!(
    SparkDialect,
    "CASE WHEN 1=1 THEN SELECT 1; END CASE",
    r#"(CaseStatement
  (KeywordCase "CASE")
  (WhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (BinaryExpression
      (NumberLiteral
        (Whitespace " ")
        (Number "1"))
      (Operator
        (Eq "="))
      (NumberLiteral
        (Number "1")))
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
  (KeywordEnd "END")
  (Whitespace " ")
  (KeywordCase "CASE"))"#
  );
}
