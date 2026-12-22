use super::*;

#[test]
fn tsql__date__datediff_big__should_parse() {
  assert_expression!(
    TsqlDialect,
    "DATEDIFF_BIG(second, start_dt, end_dt)",
    r#"(CallExpression
  (Identifier "DATEDIFF_BIG")
  (LParen "(")
  (Identifier "second")
  (Comma ",")
  (Whitespace " ")
  (Identifier "start_dt")
  (Comma ",")
  (Whitespace " ")
  (Identifier "end_dt")
  (RParen ")"))"#
  );
}
