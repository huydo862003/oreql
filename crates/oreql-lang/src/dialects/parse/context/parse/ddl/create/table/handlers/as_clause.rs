//! Dispatch-table handlers for `CREATE TABLE` body/clause variants (`AS`, `LIKE`, `CLONE`, `COPY`, `TABLE`, `OF`, `PARTITION OF`)

use crate::dialects::parse::DialectParser;
use crate::dialects::parse::context::ParserContext;
use crate::types::SyntaxDispatchTable;
use crate::{OreqlDiagnosticKind, OreqlSyntaxKind};

impl ParserContext<'_> {
  /// [Dispatch handler] Parse `AS [post_as] { query | table_name }` wired via `create_table_as_clauses`
  #[inline]
  pub fn parse_create_table_as_query<D: DialectParser>(
    &mut self,
    as_clauses: &SyntaxDispatchTable,
  ) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordAs));
    self.eat_next_significant_token::<D>(); // AS
    D::parse_create_table_post_as(self);
    if let Some((entry, matched_count)) = self.match_create_table_as_clause_from::<D>(as_clauses, 0)
    {
      if let Some(parse_fn) = entry.parse_fn {
        parse_fn(self);
      } else {
        for _ in 0..matched_count {
          self.eat_next_significant_token::<D>();
        }
      }
    } else {
      D::parse_table_reference(self);
    }
  }

  /// [Dispatch handler] Parse `LIKE other_table [INCLUDING|EXCLUDING opt]...` or `LIKE (other_table)` wired via `create_table_as_clauses` / `table_constraints`
  #[inline]
  pub fn parse_create_table_like<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordLike));
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    self.eat_next_significant_token::<D>(); // LIKE
    if self.eat_if::<D>(OreqlSyntaxKind::LParen) {
      D::parse_table_reference(self);
      self.expect::<D>(
        OreqlSyntaxKind::RParen,
        OreqlDiagnosticKind::ExpectedToken { expected: ")" },
      );
    } else {
      D::parse_table_reference(self);
    }
    while matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordIncluding | OreqlSyntaxKind::KeywordExcluding
    ) {
      self.eat_next_significant_token::<D>(); // INCLUDING / EXCLUDING
      let option = self.peek_next_significant_token::<D>();
      let option_kind = option.kind;
      let option_start = option.string.start_byte_offset;
      let option_end = option.string.end_byte_offset;
      if matches!(
        option_kind,
        OreqlSyntaxKind::Eof
          | OreqlSyntaxKind::Semicolon
          | OreqlSyntaxKind::CustomStatementDelimiter
          | OreqlSyntaxKind::RParen
      ) {
        self.emit_error(
          OreqlDiagnosticKind::ExpectedIdentifier,
          option_start,
          option_end,
        );
        break;
      }
      self.eat_next_significant_token::<D>();
    }
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /// [Dispatch handler] Parse `[AS] [SHALLOW | DEEP] CLONE [OF] other_table [AT (...) | BEFORE (...)]` wired via `create_table_as_clauses`
  #[inline]
  pub fn parse_create_table_clone<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAs
        | OreqlSyntaxKind::KeywordShallow
        | OreqlSyntaxKind::KeywordDeep
        | OreqlSyntaxKind::KeywordClone
    ));
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordShallow | OreqlSyntaxKind::KeywordDeep
    ) {
      self.eat_next_significant_token::<D>();
    }
    self.eat_if::<D>(OreqlSyntaxKind::KeywordClone);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordOf);
    D::parse_table_reference(self);
    if matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAt | OreqlSyntaxKind::KeywordBefore
    ) {
      self.eat_next_significant_token::<D>();
      D::parse_expression(self);
    }
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /// [Dispatch handler] Parse `COPY other_table` wired via `create_table_as_clauses`
  #[inline]
  pub fn parse_create_table_copy<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordCopy));
    self.builder.start_node(OreqlSyntaxKind::TableCopyClause);
    self.eat_next_significant_token::<D>(); // COPY
    D::parse_table_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::TableCopyClause);
  }

  /// [Dispatch handler] Parse `[AS] TABLE other_table` wired via `create_table_as_clauses`
  #[inline]
  pub fn parse_create_table_as_table<D: DialectParser>(&mut self) {
    debug_assert!(matches!(
      self.next_significant_kind::<D>(),
      OreqlSyntaxKind::KeywordAs | OreqlSyntaxKind::KeywordTable
    ));
    self.eat_if::<D>(OreqlSyntaxKind::KeywordAs);
    self.eat_if::<D>(OreqlSyntaxKind::KeywordTable);
    D::parse_table_reference(self);
  }

  /// [Dispatch handler] Parse `OF type_name` typed table clause wired via `create_table_post_name_properties`
  #[inline]
  pub fn parse_create_table_of<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOf));
    self.builder.start_node(OreqlSyntaxKind::TableOfClause);
    self.eat_next_significant_token::<D>(); // OF
    D::parse_type_reference(self);
    self.builder.finish_node(OreqlSyntaxKind::TableOfClause);
  }

  /// [Dispatch handler] Parse `PARTITION OF parent_table` declarative partition clause wired via `create_table_post_name_properties`
  #[inline]
  pub fn parse_create_table_partition_of<D: DialectParser>(&mut self) {
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordPartition));
    self
      .builder
      .start_node(OreqlSyntaxKind::TablePartitionOfClause);
    self.eat_next_significant_token::<D>(); // PARTITION
    debug_assert!(self.is_at_significant_kind::<D>(OreqlSyntaxKind::KeywordOf));
    self.eat_if::<D>(OreqlSyntaxKind::KeywordOf);
    D::parse_table_reference(self);
    self
      .builder
      .finish_node(OreqlSyntaxKind::TablePartitionOfClause);
  }
}
