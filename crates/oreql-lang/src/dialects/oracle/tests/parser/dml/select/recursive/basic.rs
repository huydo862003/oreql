use super::*;

/// Oracle CTE SEARCH DEPTH FIRST BY col SET ordcol: hierarchical row ordering
#[test]
fn oracle__select__cte_search_depth_first__should_parse() {
  assert_tree!(
    OracleDialect,
    "WITH RECURSIVE tree AS (SELECT id FROM nodes) SEARCH DEPTH FIRST BY id SET ordcol SELECT * FROM tree",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRecursive "RECURSIVE")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "tree")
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
            (Identifier "nodes"))))
      (RParen ")")
      (CteSearchClause
        (Whitespace " ")
        (KeywordSearch "SEARCH")
        (Whitespace " ")
        (KeywordDepth "DEPTH")
        (Whitespace " ")
        (KeywordFirst "FIRST")
        (Whitespace " ")
        (KeywordBy "BY")
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (Identifier "ordcol"))))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "tree"))))"#
  );
}

/// Oracle CTE CYCLE col SET is_cycle TO '1' DEFAULT '0'
#[test]
fn oracle__select__cte_cycle__should_parse() {
  assert_tree!(
    OracleDialect,
    "WITH RECURSIVE cte AS (SELECT id, parent_id FROM t) CYCLE id SET is_cycle TO 'Y' DEFAULT 'N' SELECT * FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (Whitespace " ")
    (KeywordRecursive "RECURSIVE")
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
            (Identifier "id")
            (Comma ",")
            (Whitespace " ")
            (Identifier "parent_id")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (Whitespace " ")
            (Identifier "t"))))
      (RParen ")")
      (CteCycleClause
        (Whitespace " ")
        (KeywordCycle "CYCLE")
        (Whitespace " ")
        (Identifier "id")
        (Whitespace " ")
        (KeywordSet "SET")
        (Whitespace " ")
        (Identifier "is_cycle")
        (Whitespace " ")
        (KeywordTo "TO")
        (StringLiteral
          (Whitespace " ")
          (String "'Y'"))
        (Whitespace " ")
        (KeywordDefault "DEFAULT")
        (StringLiteral
          (Whitespace " ")
          (String "'N'")))))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (StarExpression
        (Whitespace " ")
        (Star "*"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "cte"))))"#
  );
}
