use super::*;

#[test]
fn mysql__expr__member_of__should_parse() {
  assert_expression!(
    MysqlDialect,
    "1 MEMBER OF('[1, 2, 3]')",
    r#"(MemberOfExpression
  (NumberLiteral
    (Number "1"))
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (KeywordOf "OF")
  (LParen "(")
  (StringLiteral
    (String "'[1, 2, 3]'"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__member_of__expr__should_parse() {
  assert_expression!(
    MysqlDialect,
    "1 MEMBER OF ('[1,2,3]')",
    r#"(MemberOfExpression
  (NumberLiteral
    (Number "1"))
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (LParen "(")
  (StringLiteral
    (String "'[1,2,3]'"))
  (RParen ")"))"#
  );
}

#[test]
fn mysql__member_of__column__should_parse() {
  assert_expression!(
    MysqlDialect,
    "a MEMBER OF (json_col)",
    r#"(MemberOfExpression
  (Identifier "a")
  (Whitespace " ")
  (KeywordMember "MEMBER")
  (Whitespace " ")
  (KeywordOf "OF")
  (Whitespace " ")
  (LParen "(")
  (Identifier "json_col")
  (RParen ")"))"#
  );
}
