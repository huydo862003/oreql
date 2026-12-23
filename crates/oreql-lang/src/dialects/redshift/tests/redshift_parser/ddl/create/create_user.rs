use super::*;

#[test]
fn redshift__create_user__basic__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice WITH PASSWORD 'secret'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}

#[test]
fn redshift__create_user__with_password__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice WITH PASSWORD 'secret'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordWith "WITH")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'"))"#
  );
}

#[test]
fn redshift__create_user__createdb__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice PASSWORD 'secret' CREATEDB",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'")
  (Whitespace " ")
  (Identifier "CREATEDB"))"#
  );
}

#[test]
fn redshift__create_user__connection_limit__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice PASSWORD 'secret' CONNECTION LIMIT 10",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'secret'")
  (Whitespace " ")
  (KeywordConnection "CONNECTION")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Number "10"))"#
  );
}

#[test]
fn redshift__create_user__nocreatedb__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice NOCREATEDB",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "NOCREATEDB"))"#
  );
}

#[test]
fn redshift__create_user__nocreateuser__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice NOCREATEUSER",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "NOCREATEUSER"))"#
  );
}

#[test]
fn redshift__create_user__createuser__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice CREATEUSER",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "CREATEUSER"))"#
  );
}

#[test]
fn redshift__create_user__valid_until__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice VALID UNTIL '2025-01-01'",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "VALID")
  (Whitespace " ")
  (Identifier "UNTIL")
  (Whitespace " ")
  (String "'2025-01-01'"))"#
  );
}

#[test]
fn redshift__create_user__syslog_access__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice SYSLOG ACCESS UNRESTRICTED",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "SYSLOG")
  (Whitespace " ")
  (Identifier "ACCESS")
  (Whitespace " ")
  (Identifier "UNRESTRICTED"))"#
  );
}

#[test]
fn redshift__create_user__session_timeout__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice SESSION TIMEOUT 300",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordSession "SESSION")
  (Whitespace " ")
  (Identifier "TIMEOUT")
  (Whitespace " ")
  (Number "300"))"#
  );
}

#[test]
fn redshift__create_user__connection_limit_unlimited__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice CONNECTION LIMIT UNLIMITED",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (KeywordConnection "CONNECTION")
  (Whitespace " ")
  (KeywordLimit "LIMIT")
  (Whitespace " ")
  (Identifier "UNLIMITED"))"#
  );
}

#[test]
fn redshift__create_user__in_group__should_parse() {
  assert_tree!(
    RedshiftDialect,
    "CREATE USER alice PASSWORD 'pass' IN GROUP mygroup",
    r#"(CreateUserStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordUser "USER")
  (Whitespace " ")
  (Identifier "alice")
  (Whitespace " ")
  (Identifier "PASSWORD")
  (Whitespace " ")
  (String "'pass'")
  (Whitespace " ")
  (KeywordIn "IN")
  (Whitespace " ")
  (KeywordGroupOf "GROUP")
  (Whitespace " ")
  (Identifier "mygroup"))"#
  );
}
