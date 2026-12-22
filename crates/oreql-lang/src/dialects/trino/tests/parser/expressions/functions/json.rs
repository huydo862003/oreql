use super::*;

/// Trino JSON_ARRAY(1, 2, 3): parsed as a generic call expression
#[test]
fn trino__expr__json_array__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT JSON_ARRAY(1, 2, 3)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (CallExpression
        (Whitespace " ")
        (Identifier "JSON_ARRAY")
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
        (RParen ")")))))"#
  );
}

/// Trino JSON_OBJECT(KEY 'k' VALUE 'v') - KEY/VALUE syntax
#[test]
fn trino__expr__json_object_key_value__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT JSON_OBJECT(KEY 'k' VALUE 'v')",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (JsonObjectExpression
        (Whitespace " ")
        (KeywordJsonObject "JSON_OBJECT")
        (LParen "(")
        (KeywordKey "KEY")
        (Whitespace " ")
        (String "'k'")
        (Whitespace " ")
        (KeywordValue "VALUE")
        (Whitespace " ")
        (String "'v'")
        (RParen ")")))))"#
  );
}
