use super::*;

#[test]
fn base__fetch__with_next_from_cursor__should_parse() {
  assert_tree!(
    "FETCH NEXT FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

#[test]
fn base__fetch__with_forward_count__should_parse() {
  assert_tree!(
    "FETCH FORWARD 10 FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordForward "FORWARD")
  (Whitespace " ")
  (Number "10")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}
