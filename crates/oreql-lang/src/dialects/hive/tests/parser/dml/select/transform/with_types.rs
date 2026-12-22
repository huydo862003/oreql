use super::*;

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

/// Hive `TRANSFORM(cols) USING 'script' AS (cols)` streaming: with explicit schema
///
/// Parses correctly as HiveStreamingSelectList with AS column list
#[test]
fn hive__select__transform_using_as_typed__should_parse() {
  assert_tree!(
    HiveDialect,
    "SELECT TRANSFORM(a, b) USING 'myscript.py' AS (c INT, d STRING) FROM t",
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
        (String "'myscript.py'"))
      (Whitespace " ")
      (KeywordAs "AS")
      (Whitespace " ")
      (LParen "(")
      (Identifier "c")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "d")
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
