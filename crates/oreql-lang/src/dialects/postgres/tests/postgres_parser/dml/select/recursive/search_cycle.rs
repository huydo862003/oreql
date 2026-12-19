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
                (Identifier "nodes"))))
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
              (Identifier "n")
              (Dot ".")
              (Identifier "id"))
            (Comma ",")
            (ColumnReference
              (Whitespace " ")
              (Identifier "n")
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
                    (Identifier "nodes"))
                  (Whitespace " ")
                  (Identifier "n")))
              (Whitespace " ")
              (KeywordJoin "JOIN")
              (TableExpression
                (TableAliasExpression
                  (TableReference
                    (Whitespace " ")
                    (Identifier "tree"))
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
        (ColumnReference
          (Whitespace " ")
          (Identifier "id"))
        (Whitespace " ")
        (KeywordSet "SET")
        (ColumnReference
          (Whitespace " ")
          (Identifier "ordercol")))))
  (SelectClause
    (Whitespace " ")
    (KeywordSelect "SELECT")
    (StarExpression
      (Whitespace " ")
      (Star "*")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "tree")))))"#
  );
}
