use super::*;

#[test]
fn redshift__json_parse__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_PARSE(col)",
    r#"(CallExpression
  (Identifier "JSON_PARSE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_serialize__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_SERIALIZE(col)",
    r#"(CallExpression
  (Identifier "JSON_SERIALIZE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__json_typeof__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "JSON_TYPEOF(col)",
    r#"(CallExpression
  (Identifier "JSON_TYPEOF")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__is_valid_json__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_VALID_JSON(col)",
    r#"(CallExpression
  (Identifier "IS_VALID_JSON")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__is_valid_json_array__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_VALID_JSON_ARRAY(col)",
    r#"(CallExpression
  (Identifier "IS_VALID_JSON_ARRAY")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__is_valid_json_object__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "IS_VALID_JSON_OBJECT(col)",
    r#"(CallExpression
  (Identifier "IS_VALID_JSON_OBJECT")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__can_json_parse__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "CAN_JSON_PARSE(col)",
    r#"(CallExpression
  (Identifier "CAN_JSON_PARSE")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}

#[test]
fn redshift__typeof__basic__should_parse() {
  assert_expression!(
    RedshiftDialect,
    "TYPEOF(col)",
    r#"(CallExpression
  (Identifier "TYPEOF")
  (LParen "(")
  (Identifier "col")
  (RParen ")"))"#
  );
}
