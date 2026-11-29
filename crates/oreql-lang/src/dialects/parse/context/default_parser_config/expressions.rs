use std::collections::{HashMap, HashSet};

use crate::OreqlSyntaxKind;
use OreqlSyntaxKind::*;

oreql_macros::dialect_config! {
  /// Binary operator `(precedence, is_right_associative)` table for Pratt parsing
  /// (e.g. `^` as bitwise XOR vs exponentiation, `:=` assignment, `<->` distance, `DIV`)
  pub struct BinaryOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, (u8, bool)>) =
    HashMap::from([
      // Assignment (right-associative)
      (ColonEq, (10, true)),
      // Disjunction
      (KeywordOr, (20, false)),
      // Conjunction
      (KeywordAnd, (30, false)),
      // Equality
      (Eq, (40, false)),
      (Neq, (40, false)),
      (NullSafeEq, (40, false)),
      // Comparison
      (Gt, (50, false)),
      (Gte, (50, false)),
      (Lt, (50, false)),
      (Lte, (50, false)),
      // Bitwise
      (Amp, (60, false)),
      (Caret, (60, false)),
      (Pipe, (60, false)),
      // Term
      (Minus, (70, false)),
      (Plus, (70, false)),
      (KeywordMod, (70, false)),
      (KeywordCollate, (70, false)),
      // Factor
      (KeywordDiv, (80, false)),
      (LRArrow, (80, false)),
      (Slash, (80, false)),
      (Star, (80, false)),
    ]);

  /// Prefix (unary) operator right-binding power table for Pratt parsing
  /// Controls which prefix operators are available in a dialect and their binding power
  /// (e.g. `-x`, `+x`, `~x`, `NOT x`)
  pub struct PrefixOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, u8>) =
    HashMap::from([
      (KeywordNot, 35),
      (Plus, 85),
      (Minus, 85),
      (Tilde, 85),
    ]);

  /// Postfix operator left-binding power table for Pratt parsing
  /// (e.g. `(+)` Oracle outer join marker, `x -> expr` lambda, `arg => val` kwarg, `(...)`, `[...]`, `{...}`)
  pub struct PostfixOperatorPrecedenceConfig(HashMap<OreqlSyntaxKind, u8>) =
    HashMap::from([
      (Arrow, 15),
      (FatArrow, 15),
      (LParen, 90),
      (LBracket, 90),
      (LBrace, 90),
    ]);

  /// Prefix qualifier keywords/tokens for normal expressions,
  /// e.g. `DATE '2024-01-01'`, `INTERVAL '1 day'`
  pub struct ExpressionPrefixQualifierConfig(HashSet<OreqlSyntaxKind>) = HashSet::new();

  /// Postfix qualifier keywords/tokens for normal expressions,
  /// e.g. `expr AT TIME ZONE 'UTC'`, `expr COLLATE utf8mb4_unicode_ci`
  pub struct ExpressionPostfixQualifierConfig(HashSet<OreqlSyntaxKind>) = HashSet::new();

  /// Qualifier keywords that can follow a table expression,
  /// e.g. `tbl PIVOT (...)`, `tbl UNPIVOT (...)`, `tbl TABLESAMPLE (10 PERCENT)`
  pub struct TableExpressionPostfixQualifierConfig(HashSet<OreqlSyntaxKind>) = HashSet::from([
    KeywordPivot,
    KeywordUnpivot,
    KeywordTableSample,
  ]);

  /// Whether lambda arguments can carry explicit type annotations,
  /// e.g. `(x INT) -> x + 1`
  pub struct TypedLambdaArgsConfig(bool) = false;
}
