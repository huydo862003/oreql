use super::*;

#[test]
fn hive__get_json_object__basic__should_parse() {
  assert_expression!(
    HiveDialect,
    "GET_JSON_OBJECT(col, '$.key')",
    r#"(CallExpression
  (Identifier "GET_JSON_OBJECT")
  (LParen "(")
  (Identifier "col")
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'$.key'"))
  (RParen ")"))"#
  );
}

/// GET_JSON_OBJECT: extracts a JSON scalar from a JSON string
#[test]
fn hive__expr__get_json_object__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT GET_JSON_OBJECT(col, '$.key') FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "GET_JSON_OBJECT")
        (LParen "(")
        (Identifier "col")
        (Comma ",")
        (StringLiteral
          (Whitespace " ")
          (String "'$.key'"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
