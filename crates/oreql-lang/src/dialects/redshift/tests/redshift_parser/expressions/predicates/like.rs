use super::*;

#[test]
fn redshift__like__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn redshift__not_like__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col NOT LIKE '%foo%'",
    r#"(LikeExpression
  (Identifier "col")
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
fn redshift__like_escape__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col LIKE '%foo\\%' ESCAPE '\\'",
    r#"(LikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo\\%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'\\'")))"#
  );
}

#[test]
fn redshift__ilike__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col ILIKE '%foo%'",
    r#"(IlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn redshift__not_ilike__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col NOT ILIKE '%foo%'",
    r#"(IlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordIlike "ILIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn redshift__similar_to__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col SIMILAR TO '%foo%'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}

#[test]
fn redshift__not_similar_to__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col NOT SIMILAR TO '%foo%'",
    r#"(SimilarToExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordSimilarTo "SIMILAR TO")
  (StringLiteral
    (Whitespace " ")
    (String "'%foo%'")))"#
  );
}
