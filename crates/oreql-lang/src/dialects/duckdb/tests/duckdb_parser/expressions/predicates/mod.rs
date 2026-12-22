use super::*;

#[test]
fn duckdb__expr__predicate__is_null__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_not_null__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NOT NULL",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}

#[test]
fn duckdb__expr__predicate__between__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x BETWEEN 1 AND 10",
    r#"(BetweenExpression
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
    (Number "10")))"#
  );
}

#[test]
fn duckdb__expr__predicate__in_list__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IN (1, 2, 3)",
    r#"(InExpression
  (Identifier "x")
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
fn duckdb__expr__predicate__not_in__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__predicate__like__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn duckdb__expr__predicate__ilike__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name ILIKE '%foo%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn duckdb__expr__predicate__similar_to__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name SIMILAR TO 'foo.*'",
    r#"(Identifier "name")"#
  );
}

#[test]
fn duckdb__expr__predicate__is_distinct_from__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a IS DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_not_distinct_from__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "a IS NOT DISTINCT FROM b",
    r#"(IsExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordDistinct "DISTINCT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "b"))"#
  );
}

#[test]
fn duckdb__expr__predicate__glob__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name GLOB '*.csv'",
    r#"(GlobExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*.csv'")))"#
  );
}

#[test]
fn duckdb__expr__predicate__not_glob__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name NOT GLOB '*.csv'",
    r#"(GlobExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*.csv'")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_true__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_false__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS FALSE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordFalse "FALSE")))"#
  );
}

#[test]
fn duckdb__expr__predicate__is_not_true__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x IS NOT TRUE",
    r#"(IsExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordIs "IS")
  (Whitespace " ")
  (KeywordNot "NOT")
  (BooleanLiteral
    (Whitespace " ")
    (KeywordTrue "TRUE")))"#
  );
}

#[test]
fn duckdb__expr__predicate__not_between__should_parse() {
  assert_expression!(
    DuckdbDialect,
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
fn duckdb__expr__predicate__not_like__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "name NOT LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "name")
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
fn duckdb__expr__predicate__any_subquery__should_parse() {
  assert_expression!(
    DuckdbDialect,
    "x > ANY (SELECT v FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (SubqueryExpression
      (Whitespace " ")
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (SelectExpressionList
            (Whitespace " ")
            (Identifier "v")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")"))))"#
  );
}
