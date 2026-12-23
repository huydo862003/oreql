use super::*;

#[test]
fn redshift__set__search_path__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__set__with_equals__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET enable_result_cache_for_session = ON",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "enable_result_cache_for_session")
  (Whitespace " ")
  (Eq "=")
  (Whitespace " ")
  (KeywordOn "ON"))"#
  );
}

#[test]
fn redshift__set__local__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET LOCAL search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordLocal "LOCAL")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__set__session__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET SESSION search_path TO myschema",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "search_path")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "myschema"))"#
  );
}

#[test]
fn redshift__set__time_zone__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET TIME ZONE 'UTC'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (KeywordTimeZone "TIME ZONE")
  (StringLiteral
    (Whitespace " ")
    (String "'UTC'")))"#
  );
}

#[test]
fn redshift__set__enable_result_cache__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET enable_result_cache_for_session TO OFF",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "enable_result_cache_for_session")
  (Whitespace " ")
  (KeywordTo "TO")
  (Whitespace " ")
  (Identifier "OFF"))"#
  );
}

#[test]
fn redshift__set__query_group__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET query_group TO 'mygroup'",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "query_group")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'mygroup'")))"#
  );
}

#[test]
fn redshift__set__wlm_query_slot_count__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "SET wlm_query_slot_count TO 2",
    r#"(SetStatement
  (KeywordSet "SET")
  (Whitespace " ")
  (Identifier "wlm_query_slot_count")
  (Whitespace " ")
  (KeywordTo "TO")
  (NumberLiteral
    (Whitespace " ")
    (Number "2")))"#
  );
}
