use super::*;

#[test]
fn redshift__super_subscript__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col[0]",
    r#"(SubscriptExpression
  (Identifier "col")
  (LBracket "[")
  (NumberLiteral
    (Number "0"))
  (RBracket "]"))"#
  );
}

#[test]
fn redshift__super_object_constructor__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "OBJECT()",
    r#"(CallExpression
  (KeywordObject "OBJECT")
  (LParen "(")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__super_array_constructor__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "ARRAY(1, 2, 3)",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LParen "(")
  (NumberLiteral
    (Number "1"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "2"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "3"))
  (RParen ")"))"#
  );
}

#[test]
fn redshift__super_nested_subscript__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col[0][1]",
    r#"(SubscriptExpression
  (SubscriptExpression
    (Identifier "col")
    (LBracket "[")
    (NumberLiteral
      (Number "0"))
    (RBracket "]"))
  (LBracket "[")
  (NumberLiteral
    (Number "1"))
  (RBracket "]"))"#
  );
}

#[test]
fn redshift__super_path_access__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "col.field",
    r#"(DotExpression
  (Identifier "col")
  (Dot ".")
  (Identifier "field"))"#
  );
}
