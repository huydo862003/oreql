use super::*;

/// ROW_NUMBER() OVER (ORDER BY id)
#[test]
fn mysql__window__row_number__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT ROW_NUMBER() OVER (ORDER BY id)",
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
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")"))))))"#
  );
}

/// SUM(a) OVER (PARTITION BY b)
#[test]
fn mysql__window__sum_partition_by__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT SUM(a) OVER (PARTITION BY b)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "SUM")
          (LParen "(")
          (Identifier "a")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (PartitionByClause
            (KeywordPartitionBy "PARTITION BY")
            (Whitespace " ")
            (Identifier "b"))
          (RParen ")"))))))"#
  );
}

/// RANK() OVER (ORDER BY id)
#[test]
fn mysql__window__rank__should_parse() {
  assert_tree!(
    MysqlDialect,
    "SELECT RANK() OVER (ORDER BY id)",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (WindowCallExpression
        (CallExpression
          (Whitespace " ")
          (Identifier "RANK")
          (LParen "(")
          (RParen ")"))
        (Whitespace " ")
        (KeywordOver "OVER")
        (WindowSpecification
          (Whitespace " ")
          (LParen "(")
          (OrderByClause
            (KeywordOrderBy "ORDER BY")
            (OrderedExpression
              (Whitespace " ")
              (Identifier "id")))
          (RParen ")"))))))"#
  );
}
