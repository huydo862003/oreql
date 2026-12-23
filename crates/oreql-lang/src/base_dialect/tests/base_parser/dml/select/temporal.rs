use super::*;

/// FOR SYSTEM_TIME AS OF - ISO SQL T002 point-in-time temporal query
#[test]
fn base__from__for_system_time_as_of__should_parse() {
  assert_tree!(
    "SELECT * FROM t FOR SYSTEM_TIME AS OF '2023-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (Whitespace " ")
        (Identifier "t")
        (ForSystemTimeClause
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordSystemTime "SYSTEM_TIME")
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (KeywordOf "OF")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'")))))))"#
  );
}

/// FOR SYSTEM_TIME FROM...TO - ISO SQL T003 half-open range temporal query
#[test]
fn base__from__for_system_time_from_to__should_parse() {
  assert_tree!(
    "SELECT * FROM t FOR SYSTEM_TIME FROM '2020-01-01' TO '2023-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (Whitespace " ")
        (Identifier "t")
        (ForSystemTimeClause
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordSystemTime "SYSTEM_TIME")
          (Whitespace " ")
          (KeywordFrom "FROM")
          (StringLiteral
            (Whitespace " ")
            (String "'2020-01-01'"))
          (Whitespace " ")
          (KeywordTo "TO")
          (StringLiteral
            (Whitespace " ")
            (String "'2023-01-01'")))))))"#
  );
}

/// FOR SYSTEM_TIME BETWEEN...AND - ISO SQL T003 closed range temporal query
/// Note: `D::parse_expression` absorbs `e1 AND e2` as a BinaryExpression (AND is a binary operator)
#[test]
fn base__from__for_system_time_between__should_parse() {
  assert_tree!(
    "SELECT * FROM t FOR SYSTEM_TIME BETWEEN '2020-01-01' AND '2023-01-01'",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (Whitespace " ")
        (Identifier "t")
        (ForSystemTimeClause
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordSystemTime "SYSTEM_TIME")
          (Whitespace " ")
          (KeywordBetween "BETWEEN")
          (BinaryExpression
            (StringLiteral
              (Whitespace " ")
              (String "'2020-01-01'"))
            (Operator
              (Whitespace " ")
              (KeywordAnd "AND"))
            (StringLiteral
              (Whitespace " ")
              (String "'2023-01-01'"))))))))"#
  );
}

/// FOR SYSTEM_TIME ALL - ISO SQL T004 full history temporal query
#[test]
fn base__from__for_system_time_all__should_parse() {
  assert_tree!(
    "SELECT * FROM t FOR SYSTEM_TIME ALL",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (ForSystemTimeExpression
        (Whitespace " ")
        (Identifier "t")
        (ForSystemTimeClause
          (Whitespace " ")
          (KeywordFor "FOR")
          (Whitespace " ")
          (KeywordSystemTime "SYSTEM_TIME")
          (Whitespace " ")
          (KeywordAll "ALL"))))))"#
  );
}
