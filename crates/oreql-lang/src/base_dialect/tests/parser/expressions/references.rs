use super::*;

/// Simple identifier
#[test]
fn base__references__simple_identifier__should_parse() {
  assert_expression!("mycolumn", r#"(Identifier "mycolumn")"#);
}

/// Quoted identifier
#[test]
fn base__references__quoted_identifier__should_parse() {
  assert_expression!(
    "\"my column\"",
    r#"(Identifier "\"my column\"")"#
  );
}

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
