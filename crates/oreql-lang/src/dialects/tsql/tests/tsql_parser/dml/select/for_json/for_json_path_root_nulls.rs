use super::*;

#[test]
fn tsql__select__for_json_path_root_include_nulls__should_parse() {
  assert_tree!(
    TsqlDialect,
    "SELECT id, name FROM dbo.t FOR JSON PATH, ROOT('items'), INCLUDE_NULL_VALUES",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (SelectExpressionList
      (Whitespace " ")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (DotExpression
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
    (KeywordPath "PATH")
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
