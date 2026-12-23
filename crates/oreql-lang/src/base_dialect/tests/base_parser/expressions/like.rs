use super::*;

/// SIMILAR TO expression
#[test]
fn base__like__similar_to__should_parse() {
  assert_expression!(
    "col SIMILAR TO 'pattern'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// SIMILAR TO with ESCAPE - ISO SQL
#[test]
fn base__like__similar_to_escape__should_parse() {
  assert_expression!(
    "col SIMILAR TO '%a_b%' ESCAPE '\\'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%a_b%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}

/// NOT SIMILAR TO expression
#[test]
fn base__like__not_similar_to__should_parse() {
  assert_expression!(
    "col NOT SIMILAR TO 'pattern'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// ILIKE expression
#[test]
fn base__like__ilike__should_parse() {
  assert_expression!(
    "name ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// NOT ILIKE expression
#[test]
fn base__like__not_ilike__should_parse() {
  assert_expression!(
    "name NOT ILIKE '%smith%'",
    r#"(IlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%smith%'")))"#
  );
}

/// RLIKE expression
#[test]
fn base__like__rlike__should_parse() {
  assert_expression!(
    "name RLIKE 'pattern'",
    r#"(RlikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'pattern'")))"#
  );
}

/// GLOB expression
#[test]
fn base__like__glob__should_parse() {
  assert_expression!(
    "name GLOB '*.txt'",
    r#"(GlobExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*.txt'")))"#
  );
}

/// NOT GLOB expression
#[test]
fn base__like__not_glob__should_parse() {
  assert_expression!(
    "name NOT GLOB '*.txt'",
    r#"(GlobExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordGlob "GLOB")
  (StringLiteral
    (Whitespace " ")
    (String "'*.txt'")))"#
  );
}

/// Basic NOT LIKE expression
#[test]
fn base__like__not_like__should_parse() {
  assert_expression!(
    "name NOT LIKE '%test%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'")))"#
  );
}

/// LIKE expression with ESCAPE
#[test]
fn base__like__like_expression__should_parse() {
  assert_expression!(
    "name LIKE '%test%' ESCAPE '\\'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}
