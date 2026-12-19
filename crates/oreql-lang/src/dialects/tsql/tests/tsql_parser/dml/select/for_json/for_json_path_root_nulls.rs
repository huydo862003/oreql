use super::*;

#[test]
fn tsql__select__for_json_path_root_include_nulls__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR JSON PATH, ROOT('items'), INCLUDE_NULL_VALUES",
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
    (Identifier "PATH")
    (Comma ",")
    (Whitespace " ")
    (Identifier "ROOT")
    (LParen "(")
    (StringLiteral
      (String "'items'"))
    (RParen ")")
    (Comma ",")
    (Whitespace " ")
    (Identifier "INCLUDE_NULL_VALUES")))"#
  );
}
