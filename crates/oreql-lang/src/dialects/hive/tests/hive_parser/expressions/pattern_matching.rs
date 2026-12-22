use super::*;

#[test]
fn hive__not_rlike__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT RLIKE '^[0-9]+'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "RLIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'^[0-9]+'")))"#
  );
}

#[test]
fn hive__not_regexp__should_parse() {
  assert_expression!(
    HiveDialect,
    "col NOT REGEXP '^[a-z]'",
    r#"(RlikeExpression
  (Identifier "col")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordRlike "REGEXP")
  (StringLiteral
    (Whitespace " ")
    (String "'^[a-z]'")))"#
  );
}

#[test]
fn hive__like_escape__should_parse() {
  assert_expression!(
    HiveDialect,
    "name LIKE '%!_%' ESCAPE '!'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%!_%'"))
  (Whitespace " ")
  (KeywordEscape "ESCAPE")
  (StringLiteral
    (Whitespace " ")
    (String "'!'")))"#
  );
}

#[test]
fn hive__like__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "name LIKE '%Smith%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%Smith%'")))"#
  );
}

#[test]
fn hive__like__not_like__should_parse() {
  assert_expression!(
    HiveDialect,
    "name NOT LIKE '%Smith%'",
    r#"(LikeExpression
  (Identifier "name")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%Smith%'")))"#
  );
}
