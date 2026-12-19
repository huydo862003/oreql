use std::sync::LazyLock;

use crate::base_dialect::{
  DialectParser, DialectParserConfig, DialectTokenizerConfig, ParserContext,
};
use crate::types::{OreqlDiagnosticKind, OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxNode};

pub struct TestBaseDialect;
impl DialectParser for TestBaseDialect {
  fn tokenizer_config() -> &'static DialectTokenizerConfig<Self> {
    static CONFIG: LazyLock<DialectTokenizerConfig<TestBaseDialect>> =
      LazyLock::new(DialectTokenizerConfig::default);
    &CONFIG
  }
  fn parser_config() -> &'static DialectParserConfig<Self> {
    static CONFIG: LazyLock<DialectParserConfig<TestBaseDialect>> =
      LazyLock::new(DialectParserConfig::default);
    &CONFIG
  }
}

/* Tokenize snapshot */

pub fn tokenize_snapshot_with_delimiter<D: DialectParser>(
  source: &str,
  directive: &'static [&'static str],
) -> String {
  let pool = OreqlStringPool::new(source);
  let mut context = ParserContext::new(&pool);
  let config = DialectTokenizerConfig::<D>::builder()
    .with_dynamic_delimiter_directive(Some(directive))
    .build();
  let mut lines = Vec::new();
  loop {
    let (kind, string) = context.tokenize_next::<D>(&config);
    let text = std::str::from_utf8(string.get(&pool)).unwrap();
    lines.push(format!("({kind:?} {text:?})"));
    if kind == OreqlSyntaxKind::Eof {
      break;
    }
  }
  lines.join("\n")
}

pub fn tokenize_snapshot<D: DialectParser>(source: &str) -> String {
  let pool = OreqlStringPool::new(source);
  let mut context = ParserContext::new(&pool);
  let mut lines = Vec::new();
  loop {
    let (kind, string) = context.eat_next_token::<D>();
    let text = std::str::from_utf8(string.get(&pool)).unwrap();
    lines.push(format!("({kind:?} {text:?})"));
    if kind == OreqlSyntaxKind::Eof {
      break;
    }
  }
  lines.join("\n")
}

pub fn tokenize_and_diagnostic_snapshot<D: DialectParser>(source: &str) -> (String, Vec<String>) {
  let pool = OreqlStringPool::new(source);
  let mut context = ParserContext::new(&pool);
  let mut lines = Vec::new();
  loop {
    let (kind, string) = context.eat_next_token::<D>();
    let text = std::str::from_utf8(string.get(&pool)).unwrap();
    lines.push(format!("({kind:?} {text:?})"));
    if kind == OreqlSyntaxKind::Eof {
      break;
    }
  }
  let diagnostics = context
    .diagnostics
    .iter()
    .map(|diagnostic| diagnostic.message())
    .collect();
  (lines.join("\n"), diagnostics)
}

pub fn tokenize_json_path<D: DialectParser>(source: &str) -> Vec<(OreqlSyntaxKind, String)> {
  let pool = OreqlStringPool::new(source);
  let mut context = ParserContext::new(&pool);
  let mut tokens = Vec::new();
  loop {
    let (kind, s) = context.eat_next_json_path_token::<D>();
    if kind == OreqlSyntaxKind::Eof {
      break;
    }
    tokens.push((
      kind,
      std::str::from_utf8(s.get(&pool)).unwrap().to_string(),
    ));
  }
  tokens
}

#[macro_export]
macro_rules! assert_json_path_tokens {
  ($dialect:ty, $input:expr, $expected:expr) => {
    let input = $input;
    let expected: &[(OreqlSyntaxKind, &str)] = $expected;
    let tokens = $crate::tests::utils::tokenize_json_path::<$dialect>(input);
    let token_refs: Vec<(OreqlSyntaxKind, &str)> =
      tokens.iter().map(|(k, s)| (*k, s.as_str())).collect();
    assert_eq!(
      token_refs, expected,
      "\ninput: {input:?}"
    );
  };
}

#[macro_export]
macro_rules! assert_token_stream {
  ($dialect:ty, $input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output = $crate::tests::utils::tokenize_snapshot::<$dialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
  ($input:expr, $expected:expr) => {
    $crate::assert_token_stream!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $expected
    );
  };
}

#[macro_export]
macro_rules! assert_token_stream_custom_delimiter {
  ($dialect:ty, $input:expr, $directive:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output =
      $crate::tests::utils::tokenize_snapshot_with_delimiter::<$dialect>(input, $directive);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
  ($input:expr, $directive:expr, $expected:expr) => {
    $crate::assert_token_stream_custom_delimiter!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $directive,
      $expected
    );
  };
}

/* Parse snapshot */

pub fn parse_snapshot<D: DialectParser>(sql: &str) -> String {
  parse_and_diagnostic_snapshot::<D>(sql).0
}

pub fn parse_and_diagnostic_snapshot<D: DialectParser>(
  sql: &str,
) -> (String, Vec<OreqlDiagnosticKind>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  D::parse_statement(&mut ctx);
  let tree = ctx.builder.finish();
  let diagnostics = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
  (
    render_sexpr(tree.root(), &pool, 0),
    diagnostics,
  )
}

pub fn parse_expression_snapshot<D: DialectParser>(
  sql: &str,
) -> (String, Vec<OreqlDiagnosticKind>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  ctx.builder.start_node();
  D::parse_expression(&mut ctx);
  ctx.builder.finish_node(OreqlSyntaxKind::Program);
  let tree = ctx.builder.finish();
  let diagnostics = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
  let root = tree.root();
  let expression_output = root
    .children()
    .filter(|child| !child.kind().is_trivia_group())
    .map(|child| render_sexpr(child, &pool, 0))
    .collect::<Vec<_>>()
    .join("\n");
  (expression_output, diagnostics)
}

pub fn parse_json_path_snapshot<D: DialectParser>(input: &str) -> String {
  let pool = OreqlStringPool::new(input);
  let mut ctx = ParserContext::new(&pool);
  ctx.parse_json_path::<D>();
  let tree = ctx.builder.finish();
  render_sexpr(tree.root(), &pool, 0)
}

#[macro_export]
macro_rules! assert_json_path {
  ($dialect:ty, $input:expr, $expected:expr) => {
    let input = $input;
    let output = $crate::tests::utils::parse_json_path_snapshot::<$dialect>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
  };
}

#[macro_export]
macro_rules! assert_expression {
  ($dialect:ty, $input:expr, $expected:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_expression_snapshot::<$dialect>(input);
    assert!(
      diags.is_empty(),
      "\ninput: {input:?}\ndiagnostics: {diags:?}"
    );
    assert_eq!(output, $expected, "\ninput: {input:?}");
  };
  ($dialect:ty, $input:expr, $expected:expr, $expected_diags:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_expression_snapshot::<$dialect>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
    assert_eq!(
      diags, $expected_diags,
      "\ninput: {input:?}"
    );
  };
  ($input:expr, $expected:expr) => {
    $crate::assert_expression!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $expected
    );
  };
  ($input:expr, $expected:expr, $expected_diags:expr) => {
    $crate::assert_expression!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $expected,
      $expected_diags
    );
  };
}

pub fn render_sexpr(node: OreqlSyntaxNode, pool: &OreqlStringPool, depth: usize) -> String {
  let indent = "  ".repeat(depth);
  let kind = node.kind();
  if node.is_token() {
    let range = node.text_range();
    let bytes = &pool.source_text().as_bytes()
      [range.start_byte_offset as usize..range.end_byte_offset as usize];
    let text = std::str::from_utf8(bytes).unwrap_or("?");
    format!("{indent}({kind:?} {text:?})")
  } else {
    let children: Vec<String> = node
      .children()
      .map(|child| render_sexpr(child, pool, depth + 1))
      .collect();
    if children.is_empty() {
      format!("{indent}({kind:?})")
    } else {
      format!(
        "{indent}({kind:?}\n{})",
        children.join("\n")
      )
    }
  }
}

#[macro_export]
macro_rules! assert_tree {
  ($dialect:ty, $input:expr, $expected:expr) => {
    let input = $input;
    let output = $crate::tests::utils::parse_snapshot::<$dialect>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
  };
  ($dialect:ty, $input:expr, $expected:expr, $expected_diags:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_and_diagnostic_snapshot::<$dialect>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
    assert_eq!(
      diags, $expected_diags,
      "\ninput: {input:?}"
    );
  };
  ($input:expr, $expected:expr) => {
    $crate::assert_tree!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $expected
    );
  };
  ($input:expr, $expected:expr, $expected_diags:expr) => {
    $crate::assert_tree!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $expected,
      $expected_diags
    );
  };
}

/// Generate a local dialect with `dynamic_delimiter_directive` configured, then run parse snapshot.
/// The local dialect uses base dialect defaults for all config; the directive is the only override.
#[macro_export]
macro_rules! assert_tree_custom_delimiter {
  ($dialect:ty, $input:expr, $directive:expr, $expected:expr) => {{
    struct _D;
    static _TC: std::sync::LazyLock<$crate::base_dialect::DialectTokenizerConfig<_D>> =
      std::sync::LazyLock::new(|| {
        $crate::base_dialect::DialectTokenizerConfig::<_D>::builder()
          .with_dynamic_delimiter_directive(Some($directive))
          .build()
      });
    static _PC: std::sync::LazyLock<$crate::base_dialect::DialectParserConfig<_D>> =
      std::sync::LazyLock::new($crate::base_dialect::DialectParserConfig::<_D>::default);
    impl $crate::base_dialect::DialectParser for _D {
      fn tokenizer_config() -> &'static $crate::base_dialect::DialectTokenizerConfig<Self> {
        &_TC
      }
      fn parser_config() -> &'static $crate::base_dialect::DialectParserConfig<Self> {
        &_PC
      }
    }
    let input = $input;
    let output = $crate::tests::utils::parse_snapshot::<_D>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
  }};
  ($dialect:ty, $input:expr, $directive:expr, $expected:expr, $expected_diags:expr) => {{
    struct _D;
    static _TC: std::sync::LazyLock<$crate::base_dialect::DialectTokenizerConfig<_D>> =
      std::sync::LazyLock::new(|| {
        $crate::base_dialect::DialectTokenizerConfig::<_D>::builder()
          .with_dynamic_delimiter_directive(Some($directive))
          .build()
      });
    static _PC: std::sync::LazyLock<$crate::base_dialect::DialectParserConfig<_D>> =
      std::sync::LazyLock::new($crate::base_dialect::DialectParserConfig::<_D>::default);
    impl $crate::base_dialect::DialectParser for _D {
      fn tokenizer_config() -> &'static $crate::base_dialect::DialectTokenizerConfig<Self> {
        &_TC
      }
      fn parser_config() -> &'static $crate::base_dialect::DialectParserConfig<Self> {
        &_PC
      }
    }
    let input = $input;
    let (output, diagnostics) = $crate::tests::utils::parse_and_diagnostic_snapshot::<_D>(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
    assert_eq!(
      diagnostics, $expected_diags,
      "\ninput: {input:?}"
    );
  }};
  ($input:expr, $directive:expr, $expected:expr) => {
    $crate::assert_tree_custom_delimiter!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $directive,
      $expected
    );
  };
  ($input:expr, $directive:expr, $expected:expr, $expected_diags:expr) => {
    $crate::assert_tree_custom_delimiter!(
      $crate::tests::utils::TestBaseDialect,
      $input,
      $directive,
      $expected,
      $expected_diags
    );
  };
}
