use oreql_utils::ByteSet;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParseStatementState;
use crate::dialects::parse::context::ParserContext;
use crate::dialects::parse::parser_config::CreateTableConflictGroup;
use crate::dialects::parse::parser_config::CtasSupport;
use crate::types::SyntaxDispatchTable;

impl ParserContext<'_> {
  /// Parse `CREATE [1] TABLE [2] name [3] { schema | CTAS | LIKE | CLONE } [4]`
  ///
  /// - [1] prefix modifiers, e.g `OR REPLACE GLOBAL TEMPORARY`
  /// - [2] postfix modifiers, e.g `IF NOT EXISTS`
  /// - [3] post-name properties (shared before dispatch)
  /// - [4] post-body properties (shared after dispatch)
  #[inline]
  pub fn parse_create_table<D: DialectParser>(&mut self, config: &CreateTableConfig) {
    self.begin_statement_state(ParseStatementState::CreateTable {
      seen_conflicts: ByteSet::new(),
    });
    self
      .builder
      .start_node(OreqlSyntaxKind::CreateTableStatement);

    // CREATE
    let (create_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      create_kind,
      OreqlSyntaxKind::KeywordCreate,
      "parse_create_table called on non-CREATE token"
    );

    // [1] prefix modifiers
    D::parse_create_table_prefix_modifier(self);

    // TABLE
    let (table_kind, _) = D::eat_next_significant_token(self);
    debug_assert_eq!(
      table_kind,
      OreqlSyntaxKind::KeywordTable,
      "parse_create_table expected TABLE token"
    );

    // [2] postfix modifiers
    D::parse_create_table_postfix_modifier(self);

    // name
    D::parse_table_reference(self);

    // [3] post-name (shared)
    D::parse_create_table_post_name(self);

    // dispatch
    let kind = D::peek_next_significant_token(self).kind;
    match kind {
      OreqlSyntaxKind::LParen => D::parse_create_table_schema(self),
      OreqlSyntaxKind::KeywordAs if config.ctas_support != CtasSupport::Unsupported => {
        D::parse_create_table_as(self);
      }
      _ => {
        if let Some((_, matched_len)) = config.copy_clauses.match_prefix::<D>(self) {
          self.parse_create_table_copy_clause::<D>(matched_len);
        }
      }
    }

    // [4] post-body (shared)
    D::parse_create_table_post_body(self);

    self
      .builder
      .finish_node(OreqlSyntaxKind::CreateTableStatement);
    self.end_statement_state();
  }

  /// Schema path: `(columns) [post_schema]`
  #[inline]
  pub fn parse_create_table_schema<D: DialectParser>(&mut self, config: &CreateTableSchemaConfig) {
    D::eat_next_significant_token(self); // consume LParen
    let mut depth = 1usize;
    while depth > 0 {
      let next = D::peek_next_significant_token(self).kind;
      if next == OreqlSyntaxKind::Eof {
        break;
      }
      match next {
        OreqlSyntaxKind::LParen => depth += 1,
        OreqlSyntaxKind::RParen => depth -= 1,
        _ => {}
      }
      D::eat_next_significant_token(self);
    }
    D::parse_create_table_post_schema(self);
    if config.ctas_support == CtasSupport::QueryAndSchema
      && D::peek_next_significant_token(self).kind == OreqlSyntaxKind::KeywordAs
    {
      D::parse_create_table_as(self);
    }
  }

  /// CTAS path: `AS [post_alias] { SELECT ... | table_name }`
  #[inline]
  pub fn parse_create_table_as<D: DialectParser>(&mut self) {
    D::eat_next_significant_token(self); // consume AS
    D::parse_create_table_post_alias(self);
    match D::peek_next_significant_token(self).kind {
      OreqlSyntaxKind::KeywordSelect
      | OreqlSyntaxKind::KeywordWith
      | OreqlSyntaxKind::KeywordValues
      | OreqlSyntaxKind::LParen => D::parse_dml_query_statement(self),
      _ => D::parse_table_reference(self),
    }
  }

  /// Copy clause path: `LIKE other_table` | `[SHALLOW] CLONE other_table`
  #[inline]
  fn parse_create_table_copy_clause<D: DialectParser>(&mut self, token_count: usize) {
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    for _ in 0..token_count {
      D::eat_next_significant_token(self);
    }
    D::parse_table_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /* Config-driven positions */

  #[inline]
  pub fn parse_create_table_prefix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePrefixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  #[inline]
  pub fn parse_create_table_postfix_modifier<D: DialectParser>(
    &mut self,
    config: &CreateTablePostfixModifierConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.modifiers);
  }

  // Property positions push tokens directly into the parent CreateTableStatement
  #[inline]
  pub fn parse_create_table_post_name<D: DialectParser>(
    &mut self,
    config: &CreateTablePostNameConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_schema<D: DialectParser>(
    &mut self,
    config: &CreateTablePostSchemaConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_alias<D: DialectParser>(
    &mut self,
    config: &CreateTablePostAliasConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }

  #[inline]
  pub fn parse_create_table_post_body<D: DialectParser>(
    &mut self,
    config: &CreateTablePostBodyConfig,
  ) {
    self.parse_with_dispatch_table::<D, _>(config.properties);
  }
}

/* Per-method config wrappers */
pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub copy_clauses: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTableSchemaConfig {
  pub ctas_support: CtasSupport,
}

pub struct CreateTablePrefixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTablePostfixModifierConfig<'a> {
  pub modifiers: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTablePostNameConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTablePostSchemaConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTablePostAliasConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

pub struct CreateTablePostBodyConfig<'a> {
  pub properties: &'a SyntaxDispatchTable<CreateTableConflictGroup>,
}

#[cfg(test)]
mod tests {
  use crate::dialects::parse::DialectParser;
  use crate::dialects::parse::context::ParserContext;
  use crate::types::{OreqlStringPool, OreqlSyntaxNode, SyntaxTree};

  struct TestDialect;
  impl DialectParser for TestDialect {}

  fn parse_snapshot(sql: &str) -> String {
    let pool = OreqlStringPool::new(sql);
    let mut ctx = ParserContext::new(&pool);
    TestDialect::parse_statement(&mut ctx);
    let tree = ctx.builder.finish();
    render_sexpr(&tree, tree.root, &pool, 0)
  }

  fn render_sexpr(
    tree: &SyntaxTree,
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

  macro_rules! assert_tree {
    ($input:expr, $expected:expr) => {
      let input = $input;
      let output = parse_snapshot(input);
      assert_eq!(output, $expected, "\ninput: {input:?}");
    };
  }

  #[test]
  fn simple_create_table() {
    assert_tree!(
      "CREATE TABLE t (id INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Whitespace " ")
  (KeywordInt "INT")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_with_modifiers() {
    assert_tree!(
      "CREATE OR REPLACE TEMPORARY TABLE IF NOT EXISTS t (id INT)",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordOr "OR")
  (Whitespace " ")
  (KeywordReplace "REPLACE")
  (Whitespace " ")
  (KeywordTemporary "TEMPORARY")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (Whitespace " ")
  (KeywordIf "IF")
  (Whitespace " ")
  (KeywordNot "NOT")
  (Whitespace " ")
  (KeywordExists "EXISTS")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (Whitespace " ")
  (LParen "(")
  (Identifier "id")
  (Whitespace " ")
  (KeywordInt "INT")
  (RParen ")"))"#
    );
  }

  #[test]
  fn create_table_like() {
    assert_tree!(
      "CREATE TABLE t LIKE other",
      r#"(CreateTableStatement
  (KeywordCreate "CREATE")
  (Whitespace " ")
  (KeywordTable "TABLE")
  (TableReference
    (Whitespace " ")
    (Identifier "t"))
  (TableCopyClause
    (Whitespace " ")
    (KeywordLike "LIKE")
    (TableReference
      (Whitespace " ")
      (Identifier "other"))))"#
    );
  }
}
