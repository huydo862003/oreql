use super::*;

/// MERGE with multiple WHEN clauses including DELETE
#[test]
fn postgres__merge__multi_branch__should_parse() {
  assert_tree!(
    PostgresDialect,
    "MERGE INTO t USING s ON t.id = s.id WHEN MATCHED THEN DELETE WHEN NOT MATCHED THEN INSERT (a) VALUES (s.a)",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (TableReference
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
    (KeywordDelete "DELETE"))
  (MergeWhenClause
    (Whitespace " ")
    (KeywordWhen "WHEN")
    (Whitespace " ")
    (KeywordNot "NOT")
    (Whitespace " ")
    (KeywordMatched "MATCHED")
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordInsert "INSERT")
    (Whitespace " ")
    (LParen "(")
    (ColumnReference
      (Identifier "a"))
    (RParen ")")
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (DotExpression
          (Identifier "s")
          (Dot ".")
          (Identifier "a"))
        (RParen ")")))))"#
  );
}
