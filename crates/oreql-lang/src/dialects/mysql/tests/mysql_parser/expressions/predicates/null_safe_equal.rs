use super::*;

#[test]
fn mysql__expr__null_safe_equal__should_parse() {
  assert_expression!(
    "1 <=> NULL",
    r#"(BinaryExpression
  (NumberLiteral
    (Number "1"))
  (Operator
    (Whitespace " ")
    (NullSafeEq "<=>"))
  (NullLiteral
    (Whitespace " ")
    (KeywordNull "NULL")))"#
  );
}
