use super::*;

/// ANY expression with array
#[test]
fn base__any_all__any_array__should_parse() {
  assert_expression!(
    "x = ANY(ARRAY[1,2,3])",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (AnyExpression
    (Whitespace " ")
    (KeywordAny "ANY")
    (ParenExpression
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LBracket "[")
        (NumberLiteral
          (Number "1"))
        (Comma ",")
        (NumberLiteral
          (Number "2"))
        (Comma ",")
        (NumberLiteral
          (Number "3"))
        (RBracket "]"))
      (RParen ")"))))"#
  );
}

/// ALL expression with subquery
#[test]
fn base__any_all__all_subquery__should_parse() {
  assert_expression!(
    "x > ALL(SELECT val FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Gt ">"))
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")
    (SubqueryExpression
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (ColumnReference
            (Whitespace " ")
            (Identifier "val")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "t")))))
      (RParen ")"))))"#
  );
}

/// SOME expression with subquery
#[test]
fn base__any_all__some_subquery__should_parse() {
  assert_expression!(
    "x = SOME(SELECT val FROM t)",
    r#"(BinaryExpression
  (Identifier "x")
  (Operator
    (Whitespace " ")
    (Eq "="))
  (SomeExpression
    (Whitespace " ")
    (KeywordSome "SOME")
    (SubqueryExpression
      (LParen "(")
      (SelectStatement
        (SelectClause
          (KeywordSelect "SELECT")
          (ColumnReference
            (Whitespace " ")
            (Identifier "val")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "t")))))
      (RParen ")"))))"#
  );
}
