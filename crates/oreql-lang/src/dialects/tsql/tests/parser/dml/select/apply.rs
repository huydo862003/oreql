use super::*;

/// T-SQL CROSS APPLY: like a correlated CROSS JOIN, calls a table-valued function per row
#[test]
fn tsql__select__cross_apply__table_function__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT e.id, v.val FROM employees e CROSS APPLY dbo.GetValues(e.id) v",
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
            (DotExpression
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "GetValues"))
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

/// T-SQL OUTER APPLY: like OUTER JOIN with a table-valued function: preserves rows with no match
#[test]
fn tsql__select__outer_apply__table_function__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT e.id, v.val FROM employees e OUTER APPLY dbo.GetValues(e.id) v",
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
            (DotExpression
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "GetValues"))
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
