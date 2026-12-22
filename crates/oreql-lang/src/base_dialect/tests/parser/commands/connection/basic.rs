use super::*;

/// CONNECT TO server - ISO SQL F731
#[test]
fn base__connect__to_server__should_parse() {
  assert_tree!(
    "CONNECT TO 'myserver'",
    r#"(ConnectStatement
  (KeywordConnect "CONNECT")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'myserver'")))"#
  );
}

/// CONNECT TO server AS connection USER user - ISO SQL F731
#[test]
fn base__connect__with_connection_and_user__should_parse() {
  assert_tree!(
    "CONNECT TO 'server' AS conn USER 'admin'",
    r#"(ConnectStatement
  (KeywordConnect "CONNECT")
  (Whitespace " ")
  (KeywordTo "TO")
  (StringLiteral
    (Whitespace " ")
    (String "'server'"))
  (Whitespace " ")
  (KeywordAs "AS")
  (Whitespace " ")
  (Identifier "conn")
  (Whitespace " ")
  (KeywordUser "USER")
  (StringLiteral
    (Whitespace " ")
    (String "'admin'")))"#
  );
}

/// DISCONNECT - ISO SQL F731
#[test]
fn base__disconnect__simple__should_parse() {
  assert_tree!(
    "DISCONNECT",
    r#"(DisconnectStatement
  (KeywordDisconnect "DISCONNECT"))"#
  );
}

/// DISCONNECT ALL - ISO SQL F731 - ALL parses as AllExpression
#[test]
fn base__disconnect__all__should_parse() {
  assert_tree!(
    "DISCONNECT ALL",
    r#"(DisconnectStatement
  (KeywordDisconnect "DISCONNECT")
  (AllExpression
    (Whitespace " ")
    (KeywordAll "ALL")))"#
  );
}

/// DISCONNECT DEFAULT - ISO SQL F731
#[test]
fn base__disconnect__default__should_parse() {
  assert_tree!(
    "DISCONNECT DEFAULT",
    r#"(DisconnectStatement
  (KeywordDisconnect "DISCONNECT")
  (Whitespace " ")
  (KeywordDefault "DEFAULT"))"#
  );
}

/// GET DIAGNOSTICS - ISO SQL
#[test]
fn base__get_diagnostics__simple__should_parse() {
  assert_tree!(
    "GET DIAGNOSTICS x = ROW_COUNT",
    r#"(GetDiagnosticsStatement
  (KeywordGet "GET")
  (Whitespace " ")
  (KeywordDiagnostics "DIAGNOSTICS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "ROW_COUNT")))"#
  );
}

/// GET CURRENT DIAGNOSTICS - ISO SQL
#[test]
fn base__get_diagnostics__current__should_parse() {
  assert_tree!(
    "GET CURRENT DIAGNOSTICS x = ROW_COUNT",
    r#"(GetDiagnosticsStatement
  (KeywordGet "GET")
  (Whitespace " ")
  (Identifier "CURRENT")
  (Whitespace " ")
  (KeywordDiagnostics "DIAGNOSTICS")
  (BinaryExpression
    (Whitespace " ")
    (Identifier "x")
    (Operator
      (Whitespace " ")
      (Eq "="))
    (Whitespace " ")
    (Identifier "ROW_COUNT")))"#
  );
}
