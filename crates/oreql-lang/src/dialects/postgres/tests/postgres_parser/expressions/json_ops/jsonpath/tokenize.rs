use super::*;

/// Basic JSONPath tokenization: $.store.book[0].author
#[test]
fn postgres__jsonpath__tokenize_basic_path__should_parse() {
  assert_json_path_tokens!(
    PostgresDialect,
    "$.store.book[0].author",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "store"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "book"),
      (OreqlSyntaxKind::LBracket, "["),
      (OreqlSyntaxKind::Number, "0"),
      (OreqlSyntaxKind::RBracket, "]"),
      (OreqlSyntaxKind::Dot, "."),
      (OreqlSyntaxKind::Identifier, "author"),
    ]
  );
}

/// JSONPath wildcard: $[*]
#[test]
fn postgres__jsonpath__tokenize_wildcard__should_parse() {
  assert_json_path_tokens!(
    PostgresDialect,
    "$[*]",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::LBracket, "["),
      (OreqlSyntaxKind::Star, "*"),
      (OreqlSyntaxKind::RBracket, "]"),
    ]
  );
}

/// JSONPath filter tokenization: $[?(@.price > 10)]
#[test]
fn postgres__jsonpath__tokenize_filter__should_parse() {
  let tokens = crate::tests::utils::tokenize_json_path::<PostgresDialect>("$[?(@.price > 10)]");
  assert_eq!(tokens[0].0, OreqlSyntaxKind::Dollar);
  assert_eq!(tokens[1].0, OreqlSyntaxKind::LBracket);
  assert_eq!(tokens[2].0, OreqlSyntaxKind::Question);
  assert_eq!(tokens[3].0, OreqlSyntaxKind::LParen);
  assert_eq!(tokens[4].0, OreqlSyntaxKind::At);
  assert_eq!(tokens[5].0, OreqlSyntaxKind::Dot);
  assert_eq!(tokens[6].0, OreqlSyntaxKind::Identifier);
  assert_eq!(tokens[6].1, "price");
}

/// JSONPath quoted key tokenization: $['key with spaces']
#[test]
fn postgres__jsonpath__tokenize_quoted_key__should_parse() {
  assert_json_path_tokens!(
    PostgresDialect,
    "$['key with spaces']",
    &[
      (OreqlSyntaxKind::Dollar, "$"),
      (OreqlSyntaxKind::LBracket, "["),
      (
        OreqlSyntaxKind::String,
        "'key with spaces'"
      ),
      (OreqlSyntaxKind::RBracket, "]"),
    ]
  );
}

/* JSONPath parser tests (parse_json_path -> AST nodes) */
