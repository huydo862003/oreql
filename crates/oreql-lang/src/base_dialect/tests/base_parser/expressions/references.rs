use super::*;

/// Column reference with dotted parts produces nested DotExpression
#[test]
fn base__references__column_reference__should_parse() {
  assert_expression!(
    "a.b.c",
    r#"(DotExpression
  (DotExpression
    (Identifier "a")
    (Dot ".")
    (Identifier "b"))
  (Dot ".")
  (Identifier "c"))"#
  );
}

/// Qualified star `t.*`
#[test]
fn base__references__qualified_star__should_parse() {
  assert_expression!(
    "t.*",
    r#"(QualifiedStarExpression
  (Identifier "t")
  (Dot ".")
  (Star "*"))"#
  );
}
