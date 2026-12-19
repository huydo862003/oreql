use super::*;

/// Oracle MERGE with MATCHED and NOT MATCHED
#[test]
fn oracle__merge__matched_and_not_matched__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO t USING u ON t.id = u.id WHEN MATCHED THEN UPDATE SET t.a = u.a WHEN NOT MATCHED THEN INSERT (a) VALUES (u.a)",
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
      (Identifier "u")))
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
        (Identifier "u")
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
          (KeywordA "a"))
        (Operator
          (Whitespace " ")
          (Eq "="))
        (DotExpression
          (Whitespace " ")
          (Identifier "u")
          (Dot ".")
          (KeywordA "a")))))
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
      (KeywordA "a"))
    (RParen ")")
    (ValuesClause
      (Whitespace " ")
      (KeywordValues "VALUES")
      (ParenExpression
        (Whitespace " ")
        (LParen "(")
        (DotExpression
          (Identifier "u")
          (Dot ".")
          (KeywordA "a"))
        (RParen ")")))))"#
  );
}
