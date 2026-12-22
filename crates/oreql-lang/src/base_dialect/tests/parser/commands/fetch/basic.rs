use super::*;

/// FETCH without direction - ISO SQL cursor fetch
#[test]
fn base__fetch__bare__should_parse() {
  assert_tree!(
    "FETCH my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH FROM cursor - ISO SQL
#[test]
fn base__fetch__from_cursor__should_parse() {
  assert_tree!(
    "FETCH FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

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

/// FETCH PRIOR - ISO SQL scrollable cursor
#[test]
fn base__fetch__prior__should_parse() {
  assert_tree!(
    "FETCH PRIOR FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordPrior "PRIOR")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH FIRST - ISO SQL scrollable cursor
#[test]
fn base__fetch__first__should_parse() {
  assert_tree!(
    "FETCH FIRST FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordFirst "FIRST")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH LAST - ISO SQL scrollable cursor
#[test]
fn base__fetch__last__should_parse() {
  assert_tree!(
    "FETCH LAST FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordLast "LAST")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH ABSOLUTE n - ISO SQL scrollable cursor
#[test]
fn base__fetch__absolute__should_parse() {
  assert_tree!(
    "FETCH ABSOLUTE 5 FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordAbsolute "ABSOLUTE")
  (Whitespace " ")
  (Number "5")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH RELATIVE n - ISO SQL scrollable cursor
#[test]
fn base__fetch__relative__should_parse() {
  assert_tree!(
    "FETCH RELATIVE -1 FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordRelative "RELATIVE")
  (Whitespace " ")
  (Minus "-")
  (Number "1")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH ALL - ISO SQL cursor fetch all remaining rows
#[test]
fn base__fetch__all__should_parse() {
  assert_tree!(
    "FETCH ALL FROM my_cursor",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordAll "ALL")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor"))"#
  );
}

/// FETCH INTO variables - ISO SQL cursor fetch into
#[test]
fn base__fetch__into_variables__should_parse() {
  assert_tree!(
    "FETCH NEXT FROM my_cursor INTO v_id, v_name",
    r#"(FetchStatement
  (KeywordFetch "FETCH")
  (Whitespace " ")
  (KeywordNext "NEXT")
  (Whitespace " ")
  (KeywordFrom "FROM")
  (Whitespace " ")
  (Identifier "my_cursor")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "v_id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "v_name")))"#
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
