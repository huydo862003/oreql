use super::*;

#[test]
fn tsql__expressions__isnull__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNULL(a, 0)",
    r#"(CallExpression
  (KeywordIsnull "ISNULL")
  (LParen "(")
  (Identifier "a")
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "0"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expressions__isnumeric__should_parse() {
  assert_expression!(
    TsqlDialect,
    "ISNUMERIC('123')",
    r#"(CallExpression
  (Identifier "ISNUMERIC")
  (LParen "(")
  (StringLiteral
    (String "'123'"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expression__exists_subquery__should_parse() {
  assert_expression!(
    TsqlDialect,
    "EXISTS (SELECT 1 FROM t)",
    r#"(ExistsExpression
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
          (Identifier "t"))))
    (RParen ")")))"#
  );
}

#[test]
fn tsql__expression__not_between__should_parse() {
  assert_expression!(
    TsqlDialect,
    "x NOT BETWEEN 1 AND 10",
    r#"(BetweenExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordBetween "BETWEEN")
  (NumberLiteral
    (Whitespace " ")
    (Number "1"))
  (Whitespace " ")
  (KeywordAnd "AND")
  (NumberLiteral
    (Whitespace " ")
    (Number "10")))"#
  );
}

#[test]
fn tsql__expression__not_in__should_parse() {
  assert_expression!(
    TsqlDialect,
    "x NOT IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn tsql__expression__not_like__should_parse() {
  assert_expression!(
    TsqlDialect,
    "s NOT LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "s")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn tsql__is_true__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a IS TRUE",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn tsql__is_false__should_parse() {
  assert_expression!(
    TsqlDialect,
    "a IS FALSE",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}
