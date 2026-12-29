use super::*;

#[test]
fn oversized_entry_does_not_evict_a_cached_declaration() {
    let mut cache = Cache::default();
    let small = "color:red;";
    let declarations = parse_uncached(small);
    retain(&mut cache, small.to_owned(), &declarations);
    let before = cache.retained_bytes;
    let source = format!("--large:{};", "x".repeat(MAX_RETAINED_BYTES));
    let oversized = parse_uncached(&source);
    assert_eq!(oversized.len(), 1);
    retain(&mut cache, source, &oversized);
    assert_eq!(cache.retained_bytes, before);
    assert_eq!(cache.entries.len(), 1);
    assert_eq!(cache.entries[0].source, small);
    assert!(Arc::ptr_eq(&cache.entries[0].declarations, &declarations));
}

#[test]
fn entry_bound_evicts_oldest_and_keeps_latest_source() -> Result<(), String> {
    let _scope = Scope::enter();
    let first_source = "--entry-0: value;".to_string();
    let first = get_or_parse(&first_source);
    let mut latest_source = String::new();
    let mut latest = None;
    for index in 1..=MAX_ENTRIES {
        latest_source = format!("--entry-{index}: value;");
        latest = Some(get_or_parse(&latest_source));
    }
    let latest = latest.ok_or_else(|| "latest source was not inserted".to_string())?;
    let reloaded_first = get_or_parse(&first_source);
    let reused_latest = get_or_parse(&latest_source);
    if Arc::ptr_eq(&first, &reloaded_first) {
        return Err("oldest source was not evicted".to_string());
    }
    if !Arc::ptr_eq(&latest, &reused_latest) {
        return Err("latest source was not retained".to_string());
    }
    super::super::ACTIVE.with(|active| {
        let cache = active.borrow();
        let cache = cache
            .as_ref()
            .ok_or_else(|| "test scope must activate cache".to_string())?;
        if cache.entries.len() != MAX_ENTRIES {
            return Err("entry bound was not filled exactly".to_string());
        }
        Ok(())
    })
}

#[test]
fn entry_and_retained_memory_bounds_hold_after_many_sources() -> Result<(), String> {
    let _scope = Scope::enter();
    for index in 0..(MAX_ENTRIES + 32) {
        let source = format!("--custom-{index}: {};", "x".repeat(6_000));
        let _ = get_or_parse(&source);
    }
    super::super::ACTIVE.with(|active| {
        let cache = active.borrow();
        let cache = cache
            .as_ref()
            .ok_or_else(|| "test scope must activate cache".to_string())?;
        if cache.entries.len() > MAX_ENTRIES {
            return Err("entry bound exceeded".to_string());
        }
        if cache.retained_bytes > MAX_RETAINED_BYTES {
            return Err("retained memory bound exceeded".to_string());
        }
        if cache.retained_bytes != recompute_retained_bytes(cache) {
            return Err("retained memory accounting drifted".to_string());
        }
        Ok(())
    })
}

#[test]
fn cached_declarations_are_applied_against_each_inherited_style() {
    let _scope = Scope::enter();
    let attributes = vec![(
        "style".to_string(),
        "font-size: 2em; vertical-align: inherit;".to_string(),
    )];
    let mut first_parent = CssStyle::browser_default();
    first_parent.font_size = 10.0;
    first_parent.vertical_align = CssVerticalAlign::Top;
    let mut second_parent = CssStyle::browser_default();
    second_parent.font_size = 18.0;
    second_parent.vertical_align = CssVerticalAlign::Bottom;
    let first = CssStyle::from_attributes(&attributes, &first_parent);
    let second = CssStyle::from_attributes(&attributes, &second_parent);
    assert_eq!(first.font_size, 20.0);
    assert_eq!(second.font_size, 36.0);
    assert_eq!(first.vertical_align, CssVerticalAlign::Top);
    assert_eq!(second.vertical_align, CssVerticalAlign::Bottom);
}

#[test]
fn oversized_source_is_parsed_without_cache_retention() -> Result<(), String> {
    let _scope = Scope::enter();
    let source = format!("--oversized: {};", "x".repeat(MAX_SOURCE_BYTES));
    let declarations = get_or_parse(&source);
    if declarations.len() != 1 {
        return Err("oversized source was not parsed".to_string());
    }
    super::super::ACTIVE.with(|active| {
        let cache = active.borrow();
        if cache.as_ref().map_or(0, |cache| cache.entries.len()) != 0 {
            return Err("oversized source was retained".to_string());
        }
        Ok(())
    })
}

fn recompute_retained_bytes(cache: &super::super::Cache) -> usize {
    cache
        .entries
        .iter()
        .map(|entry| {
            entry.source.capacity()
                + size_of::<super::super::CssDeclaration>() * entry.declarations.len()
                + entry
                    .declarations
                    .iter()
                    .map(|declaration| declaration.name.capacity() + declaration.value.capacity())
                    .sum::<usize>()
        })
        .sum()
}
