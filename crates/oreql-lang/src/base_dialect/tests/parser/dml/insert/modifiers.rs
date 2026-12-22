use super::*;

/// INSERT OR REPLACE
#[test]
fn base__insert__with_or_replace__should_parse() {
  assert_tree!(
    "INSERT OR REPLACE INTO users (id, name) VALUES (1, 'alice')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'alice'"))
      (RParen ")"))))"#
  );
}

/// INSERT IGNORE
#[test]
fn base__insert__with_ignore__should_parse() {
  assert_tree!(
    "INSERT IGNORE INTO users (id) VALUES (1)",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (Whitespace " ")
  (KeywordIgnore "IGNORE")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "users")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (RParen ")"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (ParenExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (RParen ")"))))"#
  );
}

/// OVERRIDING SYSTEM VALUE - ISO SQL identity column insert override
#[test]
fn base__insert__overriding_system_value__should_parse() {
  assert_tree!(
    "INSERT INTO t (id, name) OVERRIDING SYSTEM VALUE VALUES (1, 'Alice')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (OverridingValueClause
    (Whitespace " ")
    (KeywordOverriding "OVERRIDING")
    (Whitespace " ")
    (KeywordSystem "SYSTEM")
    (Whitespace " ")
    (KeywordValue "VALUE"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "1"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'Alice'"))
      (RParen ")"))))"#
  );
}

/// OVERRIDING USER VALUE - ISO SQL identity column user value override
#[test]
fn base__insert__overriding_user_value__should_parse() {
  assert_tree!(
    "INSERT INTO t (id, name) OVERRIDING USER VALUE VALUES (2, 'Bob')",
    r#"(InsertStatement
  (KeywordInsert "INSERT")
  (IntoClause
    (Whitespace " ")
    (KeywordInto "INTO")
    (Whitespace " ")
    (Identifier "t")
    (Whitespace " ")
    (LParen "(")
    (Identifier "id")
    (Comma ",")
    (Whitespace " ")
    (Identifier "name")
    (RParen ")"))
  (OverridingValueClause
    (Whitespace " ")
    (KeywordOverriding "OVERRIDING")
    (Whitespace " ")
    (KeywordUser "USER")
    (Whitespace " ")
    (KeywordValue "VALUE"))
  (ValuesClause
    (Whitespace " ")
    (KeywordValues "VALUES")
    (TupleExpression
      (Whitespace " ")
      (LParen "(")
      (NumberLiteral
        (Number "2"))
      (Comma ",")
      (StringLiteral
        (Whitespace " ")
        (String "'Bob'"))
      (RParen ")"))))"#
  );
}
