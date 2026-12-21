use super::*;

/// UNION of two SELECT statements
#[test]
fn base__select_union() {
  assert_tree!(
    "SELECT a FROM t UNION SELECT b FROM s",
    r#"(UnionExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "b")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// UNION ALL preserves the SetQuantifier node
#[test]
fn base__select_union_all() {
  assert_tree!(
    "SELECT 1 UNION ALL SELECT 2",
    r#"(UnionExpression
  (SelectStatement
    (SelectClause
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "1")))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SetQuantifier
    (Whitespace " ")
    (KeywordAll "ALL"))
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "2"))))))"#
  );
}

/// INTERSECT of two SELECT statements
#[test]
fn base__select_intersect() {
  assert_tree!(
    "SELECT a FROM t INTERSECT SELECT a FROM s",
    r#"(IntersectExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordIntersect "INTERSECT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// EXCEPT of two SELECT statements
#[test]
fn base__select_except() {
  assert_tree!(
    "SELECT a FROM t EXCEPT SELECT a FROM s",
    r#"(ExceptExpression
  (SelectStatement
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
        (Identifier "t"))))
  (Whitespace " ")
  (KeywordExcept "EXCEPT")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (Whitespace " ")
        (Identifier "a")))
    (FromClause
      (Whitespace " ")
      (KeywordFrom "FROM")
      (TableExpression
        (Whitespace " ")
        (Identifier "s")))))"#
  );
}

/// Three-way UNION chains left-associatively via nested UnionExpression nodes
#[test]
fn base__select_union_chain() {
  assert_tree!(
    "SELECT 1 UNION SELECT 2 UNION SELECT 3",
    r#"(UnionExpression
  (UnionExpression
    (SelectStatement
      (SelectClause
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "1")))))
    (Whitespace " ")
    (KeywordUnion "UNION")
    (SelectStatement
      (SelectClause
        (Whitespace " ")
        (KeywordSelect "SELECT")
        (SelectExpressionList
          (NumberLiteral
            (Whitespace " ")
            (Number "2"))))))
  (Whitespace " ")
  (KeywordUnion "UNION")
  (SelectStatement
    (SelectClause
      (Whitespace " ")
      (KeywordSelect "SELECT")
      (SelectExpressionList
        (NumberLiteral
          (Whitespace " ")
          (Number "3"))))))"#
  );
}
