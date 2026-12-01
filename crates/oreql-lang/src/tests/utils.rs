use crate::dialects::parse::{DialectParser, ParserContext, TokenizeConfig};
use crate::types::{OreqlStringPool, OreqlSyntaxKind, OreqlSyntaxNode, OreqlSyntaxTree};

pub struct TestBaseDialect;
impl DialectParser for TestBaseDialect {}

/* Tokenize snapshot */
pub fn tokenize_snapshot<D: DialectParser>(source: &str) -> String {
  let pool = OreqlStringPool::new(source);
  let mut context = ParserContext::new(&pool);
  let config = TokenizeConfig::default();
  let mut lines = Vec::new();
  loop {
    let (kind, string) = context.eat_next_token::<D>(&config);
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
  let config = TokenizeConfig::default();
  let mut lines = Vec::new();
  loop {
    let (kind, string) = context.eat_next_token::<D>(&config);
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
  let pool = OreqlStringPool::new(sql);
  let mut ctx = ParserContext::new(&pool);
  TestBaseDialect::parse_statement(&mut ctx);
  let tree = ctx.builder.finish();
  render_sexpr(&tree, tree.root(), &pool, 0)
}

pub fn render_sexpr(
  tree: &OreqlSyntaxTree,
  node: OreqlSyntaxNode,
  pool: &OreqlStringPool,
  depth: usize,
) -> String {
  let indent = "  ".repeat(depth);
  let kind = node.kind(tree);
  if node.is_token(tree) {
    let range = node.text_range(tree);
    let bytes = &pool.source_text().as_bytes()
      [range.start_byte_offset as usize..range.end_byte_offset as usize];
    let text = std::str::from_utf8(bytes).unwrap_or("?");
    format!("{indent}({kind:?} {text:?})")
  } else {
    let children: Vec<String> = node
      .children(tree)
      .map(|child| render_sexpr(tree, child, pool, depth + 1))
      .collect();
    if children.is_empty() {
      format!("{indent}({kind:?})")
    } else {
      format!("{indent}({kind:?}\n{})", children.join("\n"))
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
}
