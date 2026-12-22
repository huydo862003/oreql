use super::*;

/// ARRAY constructor with string elements
#[test]
fn postgres__array__string_literals__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY['a', 'b', 'c']",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (StringLiteral
    (String "'a'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'b'"))
  (Comma ",")
  (StringLiteral
    (Whitespace " ")
    (String "'c'"))
  (RBracket "]"))"#
  );
}

#[test]
fn postgres__array__three_elements__should_parse() {
  assert_expression!(
    PostgresDialect,
    "ARRAY[10, 20, 30]",
    r#"(ArrayExpression
  (KeywordArray "ARRAY")
  (LBracket "[")
  (NumberLiteral
    (Number "10"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "20"))
  (Comma ",")
  (NumberLiteral
    (Whitespace " ")
    (Number "30"))
  (RBracket "]"))"#
  );
}

/// Array subscript access arr[1]
#[test]
fn postgres__expr__array_subscript__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT arr[1] FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "arr")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (RBracket "]"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// Array slice arr[1:3]
#[test]
fn postgres__expr__array_slice__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT arr[1:3] FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (SubscriptExpression
        (Whitespace " ")
        (Identifier "arr")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (Colon ":")
        (NumberLiteral
          (Number "3"))
        (RBracket "]"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

/// ARRAY(SELECT ...): array subquery constructor
#[test]
fn postgres__expr__array_subquery__should_parse() {
  assert_tree!(
    PostgresDialect,
    "SELECT ARRAY(SELECT id FROM t)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (ArrayExpression
        (Whitespace " ")
        (KeywordArray "ARRAY")
        (SubqueryExpression
          (LParen "(")
          (SelectStatement
            (SelectClause
              (KeywordSelect "SELECT")
              (SelectExpressionList
                (Whitespace " ")
                (Identifier "id")))
            (FromClause
              (Whitespace " ")
              (KeywordFrom "FROM")
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))))
          (RParen ")"))))))"#
  );
}
