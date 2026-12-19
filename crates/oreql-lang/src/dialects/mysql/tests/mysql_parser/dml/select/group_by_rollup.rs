use super::*;

#[test]
fn mysql__select__group_by_with_rollup__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT dept, COUNT(*) FROM emp GROUP BY dept WITH ROLLUP",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "dept"))
    (Comma ",")
    (CallExpression
      (Whitespace " ")
      (Identifier "COUNT")
      (LParen "(")
      (StarExpression
        (Star "*"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "emp"))))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "dept")
    (Whitespace " ")
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRollup "ROLLUP")))"#
  );
}
