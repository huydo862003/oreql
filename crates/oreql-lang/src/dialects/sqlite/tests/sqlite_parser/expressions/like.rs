use super::*;

/* basic LIKE */

/// LIKE expression with pattern
#[test]
fn like_expression() {
  assert_expression!(
    SqliteDialect,
    "x LIKE '%test%'",
    r#"(LikeExpression
  (ColumnReference
    (Identifier "x"))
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
fn not_like_expression() {
  assert_expression!(
    SqliteDialect,
    "x NOT LIKE '%test%'",
    r#"(LikeExpression
  (ColumnReference
    (Identifier "x"))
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
fn like_with_escape() {
  assert_expression!(
    SqliteDialect,
    r#"x LIKE '%test%' ESCAPE '\'"#,
    concat!(
      "(LikeExpression\n",
      "  (ColumnReference\n",
      "    (Identifier \"x\"))\n",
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
