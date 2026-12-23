use super::*;

/* basic LIKE */

/// LIKE expression with pattern
#[test]
fn sqlite__like_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x LIKE '%test%'",
    r#"(LikeExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'")))"#
  );
}

/* NOT LIKE */

/// NOT LIKE expression with pattern
#[test]
fn sqlite__not_like_expression__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    "x NOT LIKE '%test%'",
    r#"(LikeExpression
  (Identifier "x")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordLike "LIKE")
  (StringLiteral
    (Whitespace " ")
    (String "'%test%'")))"#
  );
}

/* LIKE with ESCAPE */

/// LIKE expression with ESCAPE clause
#[test]
fn sqlite__like_with_escape__basic__should_parse() {
  assert_expression!(
    SqliteDialect,
    r#"x LIKE '%test%' ESCAPE '\'"#,
    concat!(
      "(LikeExpression\n",
      "  (Identifier \"x\")\n",
      "  (Whitespace \" \")\n",
      "  (KeywordLike \"LIKE\")\n",
      "  (StringLiteral\n",
      "    (Whitespace \" \")\n",
      "    (String \"'%test%'\"))\n",
      "  (Whitespace \" \")\n",
      "  (KeywordEscape \"ESCAPE\")\n",
      "  (StringLiteral\n",
      "    (Whitespace \" \")\n",
      "    (String \"'\\\\'\")))",
    )
  );
}
