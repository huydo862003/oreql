use super::*;

#[test]
fn hive__select__lateral_view_inline__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT id, field FROM t LATERAL VIEW inline(ARRAY(STRUCT(1, 'a'))) tmp AS id, field",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "field")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (LateralViewClause
    (Whitespace " ")
    (KeywordLateralView "LATERAL VIEW")
    (CallExpression
      (Whitespace " ")
      (Identifier "inline")
      (LParen "(")
      (ArrayExpression
        (KeywordArray "ARRAY")
        (LParen "(")
        (StructExpression
          (KeywordStruct "STRUCT")
          (LParen "(")
          (NumberLiteral
            (Number "1"))
          (Comma ",")
          (StringLiteral
            (Whitespace " ")
            (String "'a'"))
          (RParen ")"))
        (RParen ")"))
      (RParen ")"))
    (Whitespace " ")
    (Identifier "tmp")
    (Whitespace " ")
    (KeywordAs "AS")
    (Whitespace " ")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "field")))"#
  );
}
