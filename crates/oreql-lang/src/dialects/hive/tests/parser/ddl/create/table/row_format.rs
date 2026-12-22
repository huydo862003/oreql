use super::*;

/// Hive `CREATE TABLE ... ROW FORMAT DELIMITED FIELDS TERMINATED BY ','`
#[test]
fn hive__create_table__row_format__delimited_fields__should_parse() {
  assert_tree!(
    HiveDialect,
    r#"CREATE TABLE t (id BIGINT) ROW FORMAT DELIMITED FIELDS TERMINATED BY ','"#,
    "(CreateTableStatement\n  (KeywordCreate \"CREATE\")\n  (Whitespace \" \")\n  (KeywordTable \"TABLE\")\n  (Whitespace \" \")\n  (Identifier \"t\")\n  (Whitespace \" \")\n  (LParen \"(\")\n  (ColumnDefinition\n    (Identifier \"id\")\n    (DataType\n      (Whitespace \" \")\n      (KeywordBigint \"BIGINT\")))\n  (RParen \")\")\n  (RowFormatProperty\n    (Whitespace \" \")\n    (KeywordRowFormat \"ROW FORMAT\")\n    (Whitespace \" \")\n    (KeywordDelimited \"DELIMITED\")\n    (Whitespace \" \")\n    (KeywordFields \"FIELDS\")\n    (Whitespace \" \")\n    (KeywordTerminated \"TERMINATED\")\n    (Whitespace \" \")\n    (KeywordBy \"BY\")\n    (StringLiteral\n      (Whitespace \" \")\n      (String \"','\"))))"
  );
}
