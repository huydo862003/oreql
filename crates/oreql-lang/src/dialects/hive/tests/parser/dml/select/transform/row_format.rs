use super::*;

/// Hive `TRANSFORM(cols) USING 'script' AS (...) ROW FORMAT DELIMITED` streaming
#[test]
fn hive__select__transform_row_format__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"SELECT TRANSFORM(id, name) USING 'myscript.py' AS (out_id INT, out_name STRING) ROW FORMAT DELIMITED FIELDS TERMINATED BY '\t' FROM t"#,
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
      (Identifier "out_id")
      (DataType
        (Whitespace " ")
        (KeywordInt "INT"))
      (Comma ",")
      (Whitespace " ")
      (Identifier "out_name")
      (DataType
        (Whitespace " ")
        (KeywordString "STRING"))
      (RParen ")")
      (RowFormatProperty
        (Whitespace " ")
        (KeywordRowFormat "ROW FORMAT")
        (Whitespace " ")
        (KeywordDelimited "DELIMITED")
        (Whitespace " ")
        (KeywordFields "FIELDS")
        (Whitespace " ")
        (KeywordTerminated "TERMINATED")
        (Whitespace " ")
        (KeywordBy "BY")
        (StringLiteral
          (Whitespace " ")
          (String "'\\t'")))))
  (FromClause
    (Whitespace " ")
    (KeywordFrom "FROM")
    (TableExpression
      (Whitespace " ")
      (Identifier "t"))))"#
  );
}
