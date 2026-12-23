use super::*;

#[test]
fn databricks__select__basic__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT a, b FROM t WHERE a = 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (WhereClause
    (Whitespace " ")
    (KeywordWhere "WHERE")
    (BinaryExpression
      (Whitespace " ")
      (Identifier "a")
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}

#[test]
fn databricks__select__with_cte__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "WITH cte AS (SELECT id FROM t) SELECT id FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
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
      (RParen ")")))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}

#[test]
fn databricks__select__join__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT a.id, b.name FROM a JOIN b ON a.id = b.id",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (DotExpression
        (Whitespace " ")
        (Identifier "a")
        (Dot ".")
        (Identifier "id"))
      (Comma ",")
      (DotExpression
        (Whitespace " ")
        (Identifier "b")
        (Dot ".")
        (Identifier "name"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (JoinExpression
      (TableExpression
        (Whitespace " ")
        (Identifier "a"))
      (Whitespace " ")
      (KeywordJoin "JOIN")
      (TableExpression
        (Whitespace " ")
        (Identifier "b"))
      (JoinOnClause
        (Whitespace " ")
        (KeywordOn "ON")
        (BinaryExpression
          (DotExpression
            (Whitespace " ")
            (Identifier "a")
            (Dot ".")
            (Identifier "id"))
          (Operator
            (Whitespace " ")
            (Eq "="))
          (DotExpression
            (Whitespace " ")
            (Identifier "b")
            (Dot ".")
            (Identifier "id")))))))"#
  );
}

#[test]
fn databricks__select__order_by_limit__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT a FROM t ORDER BY a DESC LIMIT 10",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (OrderByClause
    (Whitespace " ")
    (KeywordOrderBy "ORDER BY")
    (OrderedExpression
      (Whitespace " ")
      (Identifier "a")
      (OrderByQualifier
        (Whitespace " ")
        (KeywordDesc "DESC"))))
  (LimitClause
    (Whitespace " ")
    (KeywordLimit "LIMIT")
    (NumberLiteral
      (Whitespace " ")
      (Number "10"))))"#
  );
}

#[test]
fn databricks__select__window_function__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT ROW_NUMBER() OVER (PARTITION BY a ORDER BY b) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "ROW_NUMBER")
          (LParen "(")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "a"))
          (OrderByClause
            (Whitespace " ")
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "b")))
          (RParen ")")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn databricks__select__group_by_having__should_parse() {
  assert_tree!(
    DatabricksDialect,
    "SELECT a, count(*) FROM t GROUP BY a HAVING count(*) > 1",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "a")
      (Comma ",")
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (GroupByClause
    (Whitespace " ")
    (KeywordGroupBy "GROUP BY")
    (Whitespace " ")
    (Identifier "a"))
  (HavingClause
    (Whitespace " ")
    (KeywordHaving "HAVING")
    (BinaryExpression
      (CallExpression
        (Whitespace " ")
        (Identifier "count")
        (LParen "(")
        (StarExpression
          (Star "*"))
        (RParen ")"))
      (Operator
        (Whitespace " ")
        (Gt ">"))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))))"#
  );
}
