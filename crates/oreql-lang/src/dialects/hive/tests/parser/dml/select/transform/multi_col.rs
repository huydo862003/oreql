use super::*;

#[test]
fn hive__select__transform__multi_col__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(a, b) USING 'my_script.py' AS (x INT, y STRING) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "a")
      (Comma ",")
      (Whitespace " ")
      (Identifier "b")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'my_script.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "x")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "y")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
