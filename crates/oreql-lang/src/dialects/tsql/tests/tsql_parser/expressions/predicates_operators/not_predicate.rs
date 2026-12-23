use super::*;

#[test]
fn tsql__between__negated__should_parse() {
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
fn tsql__in__negated__should_parse() {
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
fn tsql__like__negated__should_parse() {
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
