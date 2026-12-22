use super::*;

/// Oracle CROSS APPLY: calls a table function or subquery per row (Oracle 12c+)
#[test]
fn oracle__select__cross_apply__table_function__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT e.id, v.val FROM employees e CROSS APPLY get_values(e.id) v",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "e")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "v")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "employees")
          (Whitespace " ")
          (Identifier "e")))
      (Whitespace " ")
      (KeywordCross "CROSS")
      (Whitespace " ")
      (KeywordApply "APPLY")
      (TableExpression
        (TableAliasExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "get_values")
            (LParen "(")
            (DotExpression
              (Identifier "e")
              (Dot ".")
              (Identifier "id"))
            (RParen ")"))
          (Whitespace " ")
          (Identifier "v"))))))"#
  );
}

/// Oracle OUTER APPLY: preserves rows with no matching function result (Oracle 12c+)
#[test]
fn oracle__select__outer_apply__table_function__should_parse() {
  assert_tree!(
    OracleDialect,
    "SELECT e.id, v.val FROM employees e OUTER APPLY get_values(e.id) v",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "e")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "v")
        (Dot ".")
        (Identifier "val"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (TableAliasExpression
          (Whitespace " ")
          (Identifier "employees")
          (Whitespace " ")
          (Identifier "e")))
      (Whitespace " ")
      (KeywordOuter "OUTER")
      (Whitespace " ")
      (KeywordApply "APPLY")
      (TableExpression
        (TableAliasExpression
          (CallExpression
            (Whitespace " ")
            (Identifier "get_values")
            (LParen "(")
            (DotExpression
              (Identifier "e")
              (Dot ".")
              (Identifier "id"))
            (RParen ")"))
          (Whitespace " ")
          (Identifier "v"))))))"#
  );
}
