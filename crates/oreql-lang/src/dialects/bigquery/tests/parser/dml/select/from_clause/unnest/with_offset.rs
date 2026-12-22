use super::*;

/// BigQuery UNNEST WITH OFFSET: generates positional index column alongside array elements
#[test]
fn bigquery__select__unnest_with_offset__should_parse() {
  assert_tree!(
    BigqueryDialect,
    "SELECT x, pos FROM UNNEST(arr) AS x WITH OFFSET AS pos",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "x")
      (Comma ",")
      (Whitespace " ")
      (Identifier "pos")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (WithOffsetClause
        (TableAliasExpression
          (UnnestExpression
            (Whitespace " ")
            (KeywordUnnest "UNNEST")
            (LParen "(")
            (Identifier "arr")
            (RParen ")"))
          (Whitespace " ")
          (KeywordAs "AS")
          (Whitespace " ")
          (Identifier "x"))
        (Whitespace " ")
        (KeywordWith "WITH")
        (Whitespace " ")
        (KeywordOffset "OFFSET")
        (Whitespace " ")
        (KeywordAs "AS")
        (Whitespace " ")
        (Identifier "pos")))))"#
  );
}
