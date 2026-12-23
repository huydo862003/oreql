use super::*;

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
