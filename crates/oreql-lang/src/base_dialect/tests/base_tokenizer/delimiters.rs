use super::*;

fn tokenize_with_directive(
  source: &str,
  directive: &'static [&'static str],
) -> Vec<(OreqlSyntaxKind, String)> {
  let pool = OreqlStringPool::new(source);
  let mut ctx = ParserContext::new(&pool);
  let mut config = DialectTokenizerConfig::<TestDialect>::default();
  config.dynamic_delimiter_directive = Some(directive);

  let mut tokens = Vec::new();
  loop {
    let (kind, token) = ctx.tokenize_next(&config);
    if kind == OreqlSyntaxKind::Eof {
      break;
    }
    if !matches!(
      kind,
      OreqlSyntaxKind::Whitespace | OreqlSyntaxKind::Newline
    ) {
      tokens.push((
        kind,
        String::from_utf8_lossy(token.get(&pool)).into_owned(),
      ));
    }
  }
  tokens
}

#[test]
fn mysql_delimiter_double_slash_and_reset() {
  let tokens = tokenize_with_directive(
    r"DELIMITER //
SELECT 1; //
DELIMITER ;
SELECT 2;",
    &["DELIMITER"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER //".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::Semicolon,
        ";".to_string()
      ),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "//".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER ;".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "2".to_string()),
      (
        OreqlSyntaxKind::Semicolon,
        ";".to_string()
      ),
    ]
  );
}

#[test]
fn mysql_delimiter_double_semicolon_and_at() {
  let tokens = tokenize_with_directive(
    r"DELIMITER ;;
SELECT 1;;
DELIMITER @@
SELECT 2@@
DELIMITER @
SELECT 3@",
    &["DELIMITER"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER ;;".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        ";;".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER @@".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "2".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "@@".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER @".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "3".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "@".to_string()
      ),
    ]
  );
}

#[test]
fn mysql_delimiter_keyword_like_go_and_end() {
  let tokens = tokenize_with_directive(
    r"DELIMITER GO
SELECT 1 GO
DELIMITER END
SELECT 2 END",
    &["DELIMITER"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER GO".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "GO".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER END".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "2".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "END".to_string()
      ),
    ]
  );
}

#[test]
fn delimiter_comment_tokens_double_dash_and_block_comment() {
  let tokens = tokenize_with_directive(
    r"DELIMITER --
SELECT 1--
DELIMITER /**/
SELECT 2/**/",
    &["DELIMITER"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER --".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "--".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "DELIMITER /**/".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "2".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "/**/".to_string()
      ),
    ]
  );
}

#[test]
fn db2_comment_directive_set_terminator() {
  let tokens = tokenize_with_directive(
    r"--#SET TERMINATOR @
SELECT 1@",
    &["--#SET", "TERMINATOR"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "--#SET TERMINATOR @".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "@".to_string()
      ),
    ]
  );
}

#[test]
fn db2_non_directive_hash_comment_is_line_comment() {
  let tokens = tokenize_with_directive(
    r"--# just a comment
SELECT 1;",
    &["--#SET", "TERMINATOR"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::LineComment,
        "--# just a comment".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::Semicolon,
        ";".to_string()
      ),
    ]
  );
}

#[test]
fn oracle_set_sqlterminator_and_regular_set() {
  let tokens = tokenize_with_directive(
    r"SET sqlterminator !
SELECT 1!
SET sqlterminator ;
SET x = 1;",
    &["SET", "SQLTERMINATOR"],
  );
  assert_eq!(
    tokens,
    vec![
      (
        OreqlSyntaxKind::DelimiterLine,
        "SET sqlterminator !".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSelect,
        "SELECT".to_string()
      ),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::CustomStatementDelimiter,
        "!".to_string()
      ),
      (
        OreqlSyntaxKind::DelimiterLine,
        "SET sqlterminator ;".to_string()
      ),
      (
        OreqlSyntaxKind::KeywordSet,
        "SET".to_string()
      ),
      (
        OreqlSyntaxKind::Identifier,
        "x".to_string()
      ),
      (OreqlSyntaxKind::Eq, "=".to_string()),
      (OreqlSyntaxKind::Number, "1".to_string()),
      (
        OreqlSyntaxKind::Semicolon,
        ";".to_string()
      ),
    ]
  );
}
