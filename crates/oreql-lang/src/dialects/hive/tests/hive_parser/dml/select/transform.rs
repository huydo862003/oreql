use super::*;

#[test]
fn hive__select__transform__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(id, name) USING 'myscript.py' AS (out1, out2) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'myscript.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "out1")
      (Comma ",")
      (Whitespace " ")
      (Identifier "out2")
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}

#[test]
fn hive__select__transform_with_types__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(id, name) USING 'myscript.py' AS (out1 STRING, out2 INT) FROM t",
    r#"(SelectStatement
  (SelectClause
    (KeywordSelect "SELECT")
    (HiveStreamingSelectList
      (Whitespace " ")
      (KeywordTransform "TRANSFORM")
      (LParen "(")
      (Identifier "id")
      (Comma ",")
      (Whitespace " ")
      (Identifier "name")
      (RParen ")")
      (Whitespace " ")
      (KeywordUsing "USING")
      (StringLiteral
        (Whitespace " ")
        (String "'myscript.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "out1")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "out2")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (RParen ")")))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
