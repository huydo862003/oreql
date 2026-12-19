use super::*;

#[test]
fn tsql__select__for_json_auto_include_nulls__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR JSON AUTO, INCLUDE_NULL_VALUES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (ColumnReference
      (Whitespace " ")
      (Identifier "id"))
    (Comma ",")
    (ColumnReference
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (TableReference
        (Whitespace " ")
        (Identifier "dbo")
        (Dot ".")
        (Identifier "t"))))
  (ForJsonClause
    (Whitespace " ")
    (KeywordFor "FOR")
    (Whitespace " ")
    (KeywordJson "JSON")
    (Whitespace " ")
    (Identifier "AUTO")
    (Comma ",")
    (Whitespace " ")
    (Identifier "INCLUDE_NULL_VALUES")))"#
  );
}
