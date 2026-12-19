use super::*;

#[test]
fn oracle__merge__when_matched_update_delete_where__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO target t USING source s ON (t.id = s.id) WHEN MATCHED THEN UPDATE SET t.val = s.val DELETE WHERE t.val = 0",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableAliasExpression
    (TableReference
      (Whitespace " ")
      (KeywordTarget "target"))
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (TableAliasExpression
      (TableReference
        (Whitespace " ")
        (KeywordSource "source"))
      (Whitespace " ")
      (Identifier "s")))
  (JoinOnClause
    (Whitespace " ")
    (KeywordOn "ON")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (BinaryExpression
        (DotExpression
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
          (Identifier "id")))
      (RParen ")")))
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
          (Identifier "val"))))
    (Whitespace " ")
    (KeywordDelete "DELETE")
    (WhereClause
      (Whitespace " ")
      (KeywordWhere "WHERE")
      (BinaryExpression
        (DotExpression
          (Whitespace " ")
          (Identifier "t")
          (Dot ".")
          (Identifier "val"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (NumberLiteral
          (Whitespace " ")
          (Number "0"))))))"#
  );
}
