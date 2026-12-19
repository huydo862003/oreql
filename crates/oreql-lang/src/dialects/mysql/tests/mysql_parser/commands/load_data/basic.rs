use super::*;

#[test]
fn mysql__load_data_infile__should_parse() {
  assert_tree!(
    MysqlDialect,
    "LOAD DATA INFILE 'data.csv' INTO TABLE users",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordInfile "INFILE")
  (StringLiteral
    (Whitespace " ")
    (String "'data.csv'"))
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableReference
      (Whitespace " ")
      (Identifier "users"))))"#
  );
}

#[test]
fn mysql__load_data_local_options__should_parse() {
  assert_tree!(
    MysqlDialect,
    "LOAD DATA LOCAL INFILE 'data.csv' REPLACE INTO TABLE users FIELDS TERMINATED BY ','",
    r#"(LoadStatement
  (KeywordLoad "LOAD")
  (Whitespace " ")
  (KeywordData "DATA")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (KeywordInfile "INFILE")
  (StringLiteral
    (Whitespace " ")
    (String "'data.csv'"))
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (KeywordTable "TABLE")
    (TableReference
      (Whitespace " ")
      (Identifier "users")))
  (Whitespace " ")
  (KeywordFields "FIELDS")
  (Whitespace " ")
  (KeywordTerminated "TERMINATED")
  (Whitespace " ")
  (KeywordBy "BY")
  (StringLiteral
    (Whitespace " ")
    (String "','")))"#
  );
}
