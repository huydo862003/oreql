use super::*;

#[test]
fn tsql__case_when__searched__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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

#[test]
fn tsql__case_when__simple__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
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

#[test]
fn tsql__case_simple__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CASE x WHEN 1 THEN 'a' WHEN 2 THEN 'b' ELSE 'c' END",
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
      (String "'b'")))
  (ElseClause
    (Whitespace " ")
    (KeywordElse "ELSE")
    (StringLiteral
      (Whitespace " ")
      (String "'c'")))
  (Whitespace " ")
  (KeywordEnd "END"))"#
  );
}

#[test]
fn tsql__not_exists__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "NOT EXISTS (SELECT 1 FROM t WHERE id = 1)",
    r#"(UnaryExpression
  (Operator
    (KeywordNot "NOT"))
  (ExistsExpression
    (Whitespace " ")
    (KeywordExists "EXISTS")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (NumberLiteral
              (Whitespace " ")
              (Number "1"))))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t")))
        (WhereClause
          (Whitespace " ")
          (KeywordWhere "WHERE")
          (BinaryExpression
            (Whitespace " ")
            (Identifier "id")
            (Operator
              (Whitespace " ")
              (Eq "="))
            (NumberLiteral
              (Whitespace " ")
              (Number "1")))))
      (RParen ")"))))"#
  );
}

#[test]
fn tsql__in_subquery__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "x IN (SELECT id FROM t)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (SubqueryExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (Whitespace " ")
          (Identifier "id")))
      (FromClause
        (Whitespace " ")
        (KeywordFrom "FROM")
        (TableExpression
          (Whitespace " ")
          (Identifier "t")))))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__between_and_compound__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "x BETWEEN 1 AND 10 AND y > 0",
    r#"(BinaryExpression
  (BetweenExpression
    (Identifier "x")
    (Whitespace " ")
    (KeywordBetween "BETWEEN")
    (NumberLiteral
      (Whitespace " ")
      (Number "1"))
    (Whitespace " ")
    (KeywordAnd "AND")
    (NumberLiteral
      (Whitespace " ")
      (Number "10")))
  (Operator
    (Whitespace " ")
    (KeywordAnd "AND"))
  (BinaryExpression
    (Whitespace " ")
    (Identifier "y")
    (Operator
      (Whitespace " ")
      (Gt ">"))
    (NumberLiteral
      (Whitespace " ")
      (Number "0"))))"#
  );
}

#[test]
fn tsql__filter_over__basic__should_parse() {
  assert_expression!(
    TsqlDialect,
    "SUM(x) FILTER (WHERE x > 0) OVER ()",
    r#"(WindowCallExpression
  (FilterExpression
    (CallExpression
      (Identifier "SUM")
      (LParen "(")
      (Identifier "x")
      (RParen ")"))
    (Whitespace " ")
    (KeywordFilter "FILTER")
    (Whitespace " ")
    (LParen "(")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "x")
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "0")))
    (RParen ")"))
  (Whitespace " ")
  (KeywordOver "OVER")
  (WindowSpecification
    (Whitespace " ")
    (LParen "(")
    (RParen ")")))"#
  );
}
