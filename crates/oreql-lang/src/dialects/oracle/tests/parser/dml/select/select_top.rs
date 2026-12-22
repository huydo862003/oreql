use super::*;

/// SELECT TOP n is T-SQL syntax - Oracle does not support it natively, but TOP is a base dialect
/// keyword so it parses as TopClause rather than failing; Oracle uses FETCH FIRST n ROWS ONLY instead
#[test]
fn oracle__select__top_n__parses_via_base_dialect() {
  assert_tree!(
    OracleDialect,
    "SELECT TOP 10 id FROM employees",
    "(SelectStatement\n  (SelectClause\n    (KeywordSelect \"SELECT\")\n    (TopClause\n      (Whitespace \" \")\n      (KeywordTop \"TOP\")\n      (NumberLiteral\n        (Whitespace \" \")\n        (Number \"10\")))\n    (SelectExpressionList\n      (Whitespace \" \")\n      (Identifier \"id\")))\n  (FromClause\n    (Whitespace \" \")\n    (KeywordFrom \"FROM\")\n    (TableExpression\n      (Whitespace \" \")\n      (Identifier \"employees\"))))"
  );
}
