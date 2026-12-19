use super::*;

#[test]
fn tsql__merge__with_cte__should_parse() {
  assert_tree!(
    TsqlDialect,
    "WITH cte AS (SELECT id, val FROM dbo.t) MERGE INTO dbo.target t USING cte s ON t.id = s.id WHEN MATCHED THEN UPDATE SET t.val = s.val",
    r#"(MergeStatement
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
          (ColumnReference
            (Whitespace " ")
            (Identifier "id"))
          (Comma ",")
          (ColumnReference
            (Whitespace " ")
            (Identifier "val")))
        (FromClause
          (Whitespace " ")
          (KeywordFrom "FROM")
          (TableExpression
            (TableReference
              (Whitespace " ")
              (Identifier "dbo")
              (Dot ".")
              (Identifier "t")))))
      (RParen ")")))
  (Whitespace " ")
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableAliasExpression
    (TableReference
      (Whitespace " ")
      (Identifier "dbo")
      (Dot ".")
      (KeywordTarget "target"))
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (TableAliasExpression
      (TableReference
        (Whitespace " ")
        (Identifier "cte"))
      (Whitespace " ")
      (Identifier "s")))
  (JoinOnClause
    (Whitespace " ")
    (KeywordOn "ON")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "t")
        (Dot ".")
        (Identifier "id"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (DotExpression
        (Whitespace " ")
        (Identifier "s")
        (Dot ".")
        (Identifier "id"))))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordUpdate "UPDATE")
    (SetClause
      (Whitespace " ")
      (KeywordSet "SET")
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "val"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "s")
          (Dot ".")
          (Identifier "val"))))))"#
  );
}
