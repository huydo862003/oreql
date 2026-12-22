use super::*;

#[test]
fn hive__select__transform__no_as__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(a) USING 'script.py' FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "a")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'script.py'"))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
