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
