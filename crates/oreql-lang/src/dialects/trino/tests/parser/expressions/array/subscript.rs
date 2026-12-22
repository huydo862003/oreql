use super::*;

/// Trino ARRAY[1, 2, 3][1]: subscript access into an array literal
#[test]
fn trino__expr__array_subscript__should_parse() {
  assert_tree!(
    TrinoDialect,
    "SELECT ARRAY[1, 2, 3][1]",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (ArrayExpression
          (Whitespace " ")
          (KeywordArray "ARRAY")
          (LBracket "[")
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
          (RBracket "]"))
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (RBracket "]")))))"#
  );
}
