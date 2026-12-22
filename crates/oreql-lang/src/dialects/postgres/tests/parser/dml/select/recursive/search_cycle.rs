use super::*;

#[test]
fn postgres__select__cte_search_depth_first__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH RECURSIVE tree AS (SELECT id, parent_id FROM nodes WHERE parent_id IS NULL UNION ALL SELECT n.id, n.parent_id FROM nodes n JOIN tree t ON n.parent_id = t.id) SEARCH DEPTH FIRST BY id SET ordercol SELECT * FROM tree",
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
      (UnionExpression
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
              (Identifier "nodes")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (IsExpression
              (Whitespace " ")
              (Identifier "parent_id")
              (Whitespace " ")
              (KeywordIs "IS")
              (NullLiteral
                (Whitespace " ")
                (KeywordNull "NULL")))))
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
              (DotExpression
                (Whitespace " ")
                (Identifier "n")
                (Dot ".")
                (Identifier "id"))
              (Comma ",")
              (DotExpression
                (Whitespace " ")
                (Identifier "n")
                (Dot ".")
                (Identifier "parent_id"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (JoinExpression
              (TableExpression
                (TableAliasExpression
                  (Whitespace " ")
                  (Identifier "nodes")
                  (Whitespace " ")
                  (Identifier "n")))
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (TableAliasExpression
                  (Whitespace " ")
                  (Identifier "tree")
                  (Whitespace " ")
                  (Identifier "t")))
              (JoinOnClause
                (Whitespace " ")
                (KeywordOn "ON")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "n")
                    (Dot ".")
                    (Identifier "parent_id"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "id"))))))))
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
        (Identifier "ordercol"))))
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

#[test]
fn postgres__select__recursive_search_breadth__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH RECURSIVE cte AS (SELECT 1 AS n UNION ALL SELECT n + 1 FROM cte WHERE n < 5) SEARCH BREADTH FIRST BY n SET ordcol SELECT * FROM cte",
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
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (AliasExpression
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))
                (Whitespace " ")
                (KeywordAs "AS")
                (Whitespace " ")
                (Identifier "n")))))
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
              (BinaryExpression
                (Whitespace " ")
                (Identifier "n")
                (Operator
                  (Whitespace " ")
                  (Plus "+"))
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1")))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (Whitespace " ")
              (Identifier "cte")))
          (WhereClause
            (Whitespace " ")
            (KeywordWhere "WHERE")
            (BinaryExpression
              (Whitespace " ")
              (Identifier "n")
              (Operator
                (Whitespace " ")
                (Lt "<"))
              (NumberLiteral
                (Whitespace " ")
                (Number "5"))))))
      (RParen ")")
      (CteSearchClause
        (Whitespace " ")
        (KeywordSearch "SEARCH")
        (Whitespace " ")
        (KeywordBreadth "BREADTH")
        (Whitespace " ")
        (KeywordFirst "FIRST")
        (Whitespace " ")
        (KeywordBy "BY")
        (Whitespace " ")
        (Identifier "n")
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
      (Identifier "cte"))))"#
  );
}

#[test]
fn postgres__select__recursive_cycle__should_parse() {
  assert_tree!(
    PostgresDialect,
    "WITH RECURSIVE cte AS (SELECT 1 AS id, 0 AS parent_id UNION ALL SELECT t.id, t.parent_id FROM t JOIN cte ON t.parent_id = cte.id) CYCLE id SET is_cycle USING path SELECT * FROM cte",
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
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (SelectExpressionList
              (AliasExpression
                (NumberLiteral
                  (Whitespace " ")
                  (Number "1"))
                (Whitespace " ")
                (KeywordAs "AS")
                (Whitespace " ")
                (Identifier "id"))
              (Comma ",")
              (AliasExpression
                (NumberLiteral
                  (Whitespace " ")
                  (Number "0"))
                (Whitespace " ")
                (KeywordAs "AS")
                (Whitespace " ")
                (Identifier "parent_id")))))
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
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "id"))
              (Comma ",")
              (DotExpression
                (Whitespace " ")
                (Identifier "t")
                (Dot ".")
                (Identifier "parent_id"))))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (JoinExpression
              (TableExpression
                (Whitespace " ")
                (Identifier "t"))
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (Whitespace " ")
                (Identifier "cte"))
              (JoinOnClause
                (Whitespace " ")
                (KeywordOn "ON")
                (BinaryExpression
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "t")
                    (Dot ".")
                    (Identifier "parent_id"))
                  (Operator
                    (Whitespace " ")
                    (Eq "="))
                  (DotExpression
                    (Whitespace " ")
                    (Identifier "cte")
                    (Dot ".")
                    (Identifier "id"))))))))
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
        (KeywordUsing "USING")
        (Whitespace " ")
        (Identifier "path"))))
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
