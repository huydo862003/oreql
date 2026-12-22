use super::*;

#[test]
fn hive__merge__schema_qualified__should_parse() {
  assert_tree!(
    HiveDialect,
    "MERGE INTO mydb.t USING mydb.s ON t.id = s.id WHEN MATCHED THEN DELETE",
    r#"(MergeStatement
  (KeywordMerge "MERGE")
  (Whitespace " ")
  (KeywordInto "INTO")
  (DotExpression
    (Whitespace " ")
    (Identifier "mydb")
    (Dot ".")
    (Identifier "t"))
  (Whitespace " ")
  (KeywordUsing "USING")
  (TableExpression
    (DotExpression
      (Whitespace " ")
      (Identifier "mydb")
      (Dot ".")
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
    (KeywordDelete "DELETE")))"#
  );
}
