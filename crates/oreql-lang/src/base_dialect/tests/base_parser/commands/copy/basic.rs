use super::*;

#[test]
fn base__copy__with_from_file__should_parse() {
  assert_tree!(
    "COPY users FROM '/tmp/data.csv'",
    r#"(CopyStatement
  (KeywordCopy "COPY")
  (TableReference
    (Whitespace " ")
    (Identifier "users"))
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (String "'/tmp/data.csv'"))"#
  );
}
