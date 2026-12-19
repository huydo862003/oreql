use super::*;

#[test]
fn oracle__merge__when_matched_and_condition__should_parse() {
  assert_tree!(
    OracleDialect,
    "MERGE INTO t USING u ON t.id = u.id WHEN MATCHED AND u.del = 1 THEN DELETE",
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
    (KeywordAnd "AND")
    (BinaryExpression
      (DotExpression
        (Whitespace " ")
        (Identifier "u")
        (Dot ".")
        (Identifier "del"))
      (Operator
        (Whitespace " ")
        (Eq "="))
      (NumberLiteral
        (Whitespace " ")
        (Number "1")))
    (Whitespace " ")
    (KeywordThen "THEN")
    (Whitespace " ")
    (KeywordDelete "DELETE")))"#
  );
}
