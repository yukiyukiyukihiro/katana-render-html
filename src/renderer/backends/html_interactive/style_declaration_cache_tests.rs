use super::super::style::{CssStyle, CssVerticalAlign};
use super::{
    Cache, MAX_ENTRIES, MAX_RETAINED_BYTES, MAX_SOURCE_BYTES, Scope, get_or_parse, parse_uncached,
    retain,
};
use std::mem::size_of;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;

type DeclarationSignature = Vec<(String, String, bool)>;

#[test]
fn parser_order_values_and_important_are_preserved() {
    let _scope = Scope::enter();
    let declarations = get_or_parse("color: red !important; margin-top: 1px; color: blue;");
    assert_eq!(
        signature(&declarations),
        vec![
            ("color".into(), "red".into(), true),
            ("margin-top".into(), "1px".into(), false),
            ("color".into(), "blue".into(), false),
        ]
    );
}

#[test]
fn changed_source_is_reparsed_and_same_source_is_reused() {
    let _scope = Scope::enter();
    let first = get_or_parse("font-size: 12px; color: red !important;");
    let reused = get_or_parse("font-size: 12px; color: red !important;");
    let changed = get_or_parse("font-size: 13px; color: red !important;");
    assert!(Arc::ptr_eq(&first, &reused));
    assert!(!Arc::ptr_eq(&first, &changed));
    assert_eq!(changed[0].value, "13px");
}

#[test]
fn nested_scope_unwind_restores_outer_cache() {
    let outer = Scope::enter();
    let source = "line-height: 1.4;";
    let outer_value = get_or_parse(source);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _nested = Scope::enter();
        let nested_value = get_or_parse(source);
        assert!(!Arc::ptr_eq(&outer_value, &nested_value));
        resume_unwind(Box::new("scope test unwind"));
    }));
    assert!(result.is_err());
    let restored = get_or_parse(source);
    assert!(Arc::ptr_eq(&outer_value, &restored));
    drop(outer);
}

#[test]
fn enter_if_absent_reuses_outer_cache_arc() {
    let outer = Scope::enter_if_absent();
    let source = "color: green;";
    let outer_value = get_or_parse(source);
    let borrowed = Scope::enter_if_absent();
    let borrowed_value = get_or_parse(source);
    assert!(Arc::ptr_eq(&outer_value, &borrowed_value));
    drop(borrowed);
    let restored = get_or_parse(source);
    assert!(Arc::ptr_eq(&outer_value, &restored));
    drop(outer);
    let uncached = get_or_parse(source);
    assert!(!Arc::ptr_eq(&outer_value, &uncached));
}

#[test]
fn enter_if_absent_reparses_changed_source_without_stale_value() {
    let outer = Scope::enter();
    let first = get_or_parse("font-size: 12px;");
    let borrowed = Scope::enter_if_absent();
    let changed = get_or_parse("font-size: 13px;");
    assert!(!Arc::ptr_eq(&first, &changed));
    assert_eq!(changed[0].value, "13px");
    drop(borrowed);
    drop(outer);
}

#[test]
fn borrowed_scope_drop_preserves_outer_entries_and_bounds() -> Result<(), String> {
    let outer = Scope::enter();
    let source = "line-height: 1.3;";
    let outer_value = get_or_parse(source);
    let borrowed = Scope::enter_if_absent();
    let borrowed_value = get_or_parse(source);
    drop(borrowed);
    let restored = get_or_parse(source);
    if !Arc::ptr_eq(&outer_value, &borrowed_value) || !Arc::ptr_eq(&outer_value, &restored) {
        return Err("borrowed scope did not preserve outer entry".to_string());
    }
    super::ACTIVE.with(|active| {
        let cache = active.borrow();
        let cache = cache
            .as_ref()
            .ok_or_else(|| "outer cache was dropped".to_string())?;
        if cache.entries.len() > MAX_ENTRIES || cache.retained_bytes > MAX_RETAINED_BYTES {
            return Err("outer cache bounds changed after borrowed drop".to_string());
        }
        Ok(())
    })?;
    drop(outer);
    Ok(())
}

#[test]
fn borrowed_scope_unwind_keeps_outer_then_fresh_scope_cleans_up() {
    let outer = Scope::enter();
    let source = "font-weight: 500;";
    let outer_value = get_or_parse(source);
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _borrowed = Scope::enter_if_absent();
        let borrowed_value = get_or_parse(source);
        assert!(Arc::ptr_eq(&outer_value, &borrowed_value));
        resume_unwind(Box::new("borrowed scope unwind"));
    }));
    assert!(result.is_err());
    let restored = get_or_parse(source);
    assert!(Arc::ptr_eq(&outer_value, &restored));
    drop(outer);
    let fresh = Scope::enter();
    let fresh_value = get_or_parse(source);
    assert!(!Arc::ptr_eq(&outer_value, &fresh_value));
    drop(fresh);
}

#[test]
fn outside_scope_does_not_reuse_cached_arc() {
    let source = "font-weight: 600;";
    let first = get_or_parse(source);
    let second = get_or_parse(source);
    assert!(!Arc::ptr_eq(&first, &second));
}

fn signature(declarations: &[super::CssDeclaration]) -> DeclarationSignature {
    declarations
        .iter()
        .map(|declaration| {
            (
                declaration.name.clone(),
                declaration.value.clone(),
                declaration.important,
            )
        })
        .collect()
}

#[path = "style_declaration_cache_entry_oversized_tests.rs"]
mod entry_oversized;
