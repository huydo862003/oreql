use super::*;

/// FOR JSON AUTO WITHOUT_ARRAY_WRAPPER removes the outer array brackets
#[test]
fn tsql__select__for_json_auto_without_array_wrapper__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id FROM t FOR JSON AUTO, WITHOUT_ARRAY_WRAPPER",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t")))
  (ForJsonClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordJson "JSON")
    (Whitespace " ")
    (KeywordAuto "AUTO")
    (Comma ",")
    (Whitespace " ")
    (Identifier "WITHOUT_ARRAY_WRAPPER")))"#
  );
}
