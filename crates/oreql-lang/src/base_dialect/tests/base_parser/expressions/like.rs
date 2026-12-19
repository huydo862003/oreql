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
