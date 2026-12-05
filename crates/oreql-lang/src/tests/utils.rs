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

#[macro_export]
macro_rules! assert_token_stream {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let expected = $expected;
    let output =
      $crate::tests::utils::tokenize_snapshot::<$crate::tests::utils::TestBaseDialect>(input);
    assert_eq!(output, expected, "\ninput: {input:?}");
  };
}

/* Parse snapshot */

pub fn parse_snapshot(sql: &str) -> String {
  parse_and_diagnostic_snapshot(sql).0
}

pub fn parse_and_diagnostic_snapshot(sql: &str) -> (String, Vec<OreqlDiagnosticKind>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  let tree = ctx.builder.finish();
  let diagnostics = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
  (
    render_sexpr(tree.root(), &pool, 0),
    diagnostics,
  )
}

pub fn parse_expression_snapshot(sql: &str) -> (String, Vec<OreqlDiagnosticKind>) {
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  ctx.builder.start_node();
  TestBaseDialect::parse_expression(&mut ctx);
  ctx.builder.finish_node(OreqlSyntaxKind::Program);
  let tree = ctx.builder.finish();
  let diagnostics = ctx.diagnostics.into_iter().map(|d| d.kind).collect();
  // Render the first child of Program (the expression itself)
  let root = tree.root();
  let expression_output = root
    .children()
    .filter(|child| !child.kind().is_trivia_group())
    .map(|child| render_sexpr(child, &pool, 0))
    .collect::<Vec<_>>()
    .join("\n");
  (expression_output, diagnostics)
}

#[macro_export]
macro_rules! assert_expression {
  ($input:expr, $expected:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_expression_snapshot(input);
    assert!(
      diags.is_empty(),
      "\ninput: {input:?}\ndiagnostics: {diags:?}"
    );
    assert_eq!(output, $expected, "\ninput: {input:?}");
  };
  ($input:expr, $expected:expr, $expected_diags:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_expression_snapshot(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
    assert_eq!(
      diags, $expected_diags,
      "\ninput: {input:?}"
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
  ($input:expr, $expected:expr) => {
    let input = $input;
    let output = $crate::tests::utils::parse_snapshot(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
  };
  ($input:expr, $expected:expr, $expected_diags:expr) => {
    let input = $input;
    let (output, diags) = $crate::tests::utils::parse_and_diagnostic_snapshot(input);
    assert_eq!(output, $expected, "\ninput: {input:?}");
    assert_eq!(
      diags, $expected_diags,
      "\ninput: {input:?}"
    );
  };
}
