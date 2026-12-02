use oreql_utils::TrieMap;

use crate::OreqlSyntaxKind;
use crate::dialects::parse::parser_config::CtasSupport;
use crate::types::{
  DispatchTable, InfixOperator, PostfixOperator, PrefixOperator, SyntaxDispatchTable,
  SyntaxKindMap, SyntaxKindSet,
};

/* Backbone configs */

pub struct StatementConfig<'a> {
  pub ddl_keywords: &'a SyntaxKindSet,
  pub dml_keywords: &'a SyntaxKindSet,
  pub dcl_keywords: &'a SyntaxKindSet,
  pub tcl_keywords: &'a SyntaxKindSet,
  pub command_keywords: &'a SyntaxKindSet,
}

pub struct IdentifierConfig<'a> {
  pub allowed_unquoted: &'a SyntaxKindSet,
}

pub struct DataTypeConfig<'a> {
  pub data_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
}

pub struct CreateConfig<'a> {
  pub creatable_objects: &'a TrieMap<OreqlSyntaxKind, OreqlSyntaxKind>,
}

pub struct CreateTableConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
}

pub struct CreateTableSchemaConfig<'a> {
  pub ctas_support: CtasSupport,
  pub as_clauses: &'a SyntaxDispatchTable,
  pub table_constraints: &'a SyntaxDispatchTable,
}

pub struct ExpressionConfig<'a> {
  pub infix_operators: &'a DispatchTable<InfixOperator>,
  pub prefix_operators: &'a SyntaxKindMap<PrefixOperator>,
  pub postfix_operators: &'a SyntaxKindMap<PostfixOperator>,
  pub prefix_atoms: &'a DispatchTable<PrefixOperator>,
  pub function_tokens: &'a SyntaxKindSet,
  pub allowed_no_paren_function_tokens: &'a SyntaxKindSet,
  pub data_type_keywords: &'a SyntaxKindSet,
  pub allowed_unquoted: &'a SyntaxKindSet,
}

/* Dispatch-handler configs */

pub struct ColumnGeneratedConstraintConfig<'a> {
  pub storage_keywords: &'a [OreqlSyntaxKind],
}

/// How `=` is handled between a table property keyword prefix and its value
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyEquals {
  /// No `=` is consumed
  None,
  /// Optional `=` is consumed if present
  Optional,
}

/// Value shape parsed after a table property keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropertyValue {
  /// Keyword-only property with no value, e.g `STRICT`, `WITHOUT ROWID`
  None,
  /// Single expression, e.g `ENGINE = InnoDB`, `LOCATION '/path'`, `WITH (...)`
  Expression,
  /// Comma-separated expression list, e.g `PARTITION BY a, b`
  ExpressionList,
  /// Single identifier, e.g `TABLESPACE ts`, `USING btree`, `ROW_FORMAT = DYNAMIC`
  Identifier,
}

/// Config for [`ParserContext::parse_table_property`](crate::dialects::parse::ParserContext::parse_table_property)
#[derive(Debug, Clone, Copy)]
pub struct TablePropertyConfig {
  pub node_kind: OreqlSyntaxKind,
  pub prefix_tokens: usize,
  pub equals: PropertyEquals,
  pub value: PropertyValue,
}

impl TablePropertyConfig {
  pub const fn expr(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    equals: PropertyEquals,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals,
      value: PropertyValue::Expression,
    }
  }

  pub const fn expr_list(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals: PropertyEquals::None,
      value: PropertyValue::ExpressionList,
    }
  }

  pub const fn ident(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    equals: PropertyEquals,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals,
      value: PropertyValue::Identifier,
    }
  }

  pub const fn flag(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      equals: PropertyEquals::None,
      value: PropertyValue::None,
    }
  }
}

/// Value shape parsed after a column constraint keyword prefix
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnConstraintValue {
  /// Keyword-only constraint, e.g `NOT NULL`, `NULL`, `AUTO_INCREMENT`, `VISIBLE`
  None,
  /// Single expression, e.g `DEFAULT 0`, `CHECK (x > 0)`, `COMMENT 'hi'`, `OPTIONS (...)`
  Expression,
  /// Single identifier, e.g `COLLATE utf8mb4`, `CHARACTER SET utf8`
  Identifier,
}

/// Config for [`ParserContext::parse_simple_column_constraint`](crate::dialects::parse::ParserContext::parse_simple_column_constraint)
#[derive(Clone, Copy)]
pub struct ColumnConstraintConfig<'a> {
  pub node_kind: OreqlSyntaxKind,
  pub prefix_tokens: usize,
  pub value: ColumnConstraintValue,
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
}

impl<'a> ColumnConstraintConfig<'a> {
  pub const fn flag(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::None,
      constraint_modifiers,
    }
  }

  pub const fn expr(
    node_kind: OreqlSyntaxKind,
    prefix_tokens: usize,
    constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  ) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Expression,
      constraint_modifiers,
    }
  }

  pub const fn ident(node_kind: OreqlSyntaxKind, prefix_tokens: usize) -> Self {
    Self {
      node_kind,
      prefix_tokens,
      value: ColumnConstraintValue::Identifier,
      constraint_modifiers: None,
    }
  }
}

/* Feature-flag handler configs */

/// Shared feature flags for key/index constraints (`PRIMARY KEY`, `UNIQUE`, `FOREIGN KEY`, `INDEX`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyConstraintFeatures(u8);

impl KeyConstraintFeatures {
  pub const NONE: Self = Self(0);
  /// Allow `ASC | DESC` on inline `PRIMARY KEY`
  pub const SORT_ORDER: Self = Self(1 << 0);
  /// Allow `USING <method>`
  pub const USING_METHOD: Self = Self(1 << 1);
  /// Allow `INCLUDE (<cols>)`
  pub const INCLUDE_COLUMNS: Self = Self(1 << 2);
  /// Allow `NULLS [NOT] DISTINCT` on `UNIQUE`
  pub const NULLS_DISTINCT: Self = Self(1 << 3);
  /// Allow `UNIQUE KEY` / `UNIQUE INDEX`
  pub const KEY_OR_INDEX: Self = Self(1 << 4);
  /// Allow inline MySQL constraint/index name before `(`
  pub const INLINE_NAME: Self = Self(1 << 5);
  pub const ALL: Self = Self(
    Self::SORT_ORDER.0
      | Self::USING_METHOD.0
      | Self::INCLUDE_COLUMNS.0
      | Self::NULLS_DISTINCT.0
      | Self::KEY_OR_INDEX.0
      | Self::INLINE_NAME.0,
  );

  #[inline]
  pub const fn contains(self, other: Self) -> bool {
    (self.0 & other.0) == other.0
  }
}

pub struct KeyConstraintConfig<'a> {
  pub constraint_modifiers: Option<&'a SyntaxDispatchTable>,
  pub features: KeyConstraintFeatures,
}

impl<'a> KeyConstraintConfig<'a> {
  pub const fn all(constraint_modifiers: &'a SyntaxDispatchTable) -> Self {
    Self {
      constraint_modifiers: Some(constraint_modifiers),
      features: KeyConstraintFeatures::ALL,
    }
  }

  pub const fn index_all() -> Self {
    Self {
      constraint_modifiers: None,
      features: KeyConstraintFeatures::ALL,
    }
  }
}
