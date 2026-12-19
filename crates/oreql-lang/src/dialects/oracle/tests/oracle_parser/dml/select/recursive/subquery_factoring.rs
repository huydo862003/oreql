use super::*;

#[test]
fn oracle__recursive_cte__subquery_factoring_search_cycle__should_parse() {
  assert_tree!(
    OracleDialect,
    "WITH cte (id, parent_id) AS (SELECT id, parent_id FROM tree WHERE parent_id IS NULL UNION ALL SELECT t.id, t.parent_id FROM tree t JOIN cte c ON t.parent_id = c.id) SEARCH DEPTH FIRST BY id SET ord CYCLE id SET is_cyc TO 'Y' DEFAULT 'N' SELECT id FROM cte",
    r#"(SelectStatement
  (WithClause
    (KeywordWith "WITH")
    (CommonTableExpressionClause
      (Whitespace " ")
      (Identifier "cte")
      (Whitespace " ")
      (LParen "(")
      (ColumnReference
        (Identifier "id"))
      (Comma ",")
      (ColumnReference
        (Whitespace " ")
        (Identifier "parent_id"))
      (RParen ")")
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (UnionExpression
        (SelectStatement
          (SelectClause
            (KeywordSelect "SELECT")
            (ColumnReference
              (Whitespace " ")
              (Identifier "id"))
            (Comma ",")
            (ColumnReference
              (Whitespace " ")
              (Identifier "parent_id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (TableExpression
              (TableReference
                (Whitespace " ")
                (Identifier "tree"))))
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
            (ColumnReference
              (Whitespace " ")
              (Identifier "t")
              (Dot ".")
              (Identifier "id"))
            (Comma ",")
            (ColumnReference
              (Whitespace " ")
              (Identifier "t")
              (Dot ".")
              (Identifier "parent_id")))
          (FromClause
            (Whitespace " ")
            (KeywordFrom "FROM")
            (JoinExpression
              (TableExpression
                (TableAliasExpression
                  (TableReference
                    (Whitespace " ")
                    (Identifier "tree"))
                  (Whitespace " ")
                  (Identifier "t")))
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (TableAliasExpression
                  (TableReference
                    (Whitespace " ")
                    (Identifier "cte"))
                  (Whitespace " ")
                  (Identifier "c")))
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
                    (Identifier "c")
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
        (ColumnReference
          (Whitespace " ")
          (Identifier "id"))
        (Whitespace " ")
        (KeywordSet "SET")
        (ColumnReference
          (Whitespace " ")
          (Identifier "ord")))
      (CteCycleClause
        (Whitespace " ")
        (KeywordCycle "CYCLE")
        (ColumnReference
          (Whitespace " ")
          (Identifier "id"))
        (Whitespace " ")
        (KeywordSet "SET")
        (ColumnReference
          (Whitespace " ")
          (Identifier "is_cyc"))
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
    (ColumnReference
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "cte")))))"#
  );
}
