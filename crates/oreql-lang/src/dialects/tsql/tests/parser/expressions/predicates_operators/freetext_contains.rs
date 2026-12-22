use super::*;

/// CONTAINS full-text search predicate
#[test]
fn tsql__freetext__contains__should_parse() {
  assert_expression!(
    TsqlDialect,
    "CONTAINS(col, 'keyword')",
    r#"(CallExpression
  (Identifier "CONTAINS")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'keyword'"))
  (RParen ")"))"#
  );
}
