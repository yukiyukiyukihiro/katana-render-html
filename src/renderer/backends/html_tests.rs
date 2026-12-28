use super::{HtmlRenderInput, HtmlRenderer, HtmlRuntimeError};

type TestResult<T = ()> = Result<T, String>;

#[test]
fn renders_static_css_and_excludes_document_metadata() -> TestResult {
    let output = render(
        r#"<!doctype html>
<html><head><title>Hidden metadata</title><style>
body { color: red; }
.note { font-weight: bold; }
#card { color: blue; font-style: italic; }
</style><script>window.bad = true;</script></head>
<body><p class="note">Visible</p><p id="card" style="color: green">Card</p></body></html>"#,
    )?;

    assert!(
        output.contains(r#"<p class="note" style="color: red; font-weight: bold">Visible</p>"#)
    );
    assert!(output.contains(r#"<p id="card" style="color: green; font-style: italic">Card</p>"#));
    for hidden in ["Hidden metadata", "window.bad", "<script", "<style"] {
        assert!(!output.contains(hidden), "{output}");
    }
    Ok(())
}

#[test]
fn keeps_more_specific_css_when_a_later_rule_is_weaker() -> TestResult {
    let output = render(
        "<style>#card { color: blue; } .note { color: red; }</style><p id=card class=note>Card</p>",
    )?;

    assert!(output.contains(r#"style="color: blue""#), "{output}");
    Ok(())
}

#[test]
fn evaluates_inline_scripts_against_the_html5_dom() -> TestResult {
    let output = render(
        "<style>#state { color: red; }</style><p id=state>Static</p><script>const state = document.getElementById('state'); state.textContent = 'mutated'; state.style.color = 'blue';</script>",
    )?;

    assert!(output.contains("mutated"), "{output}");
    assert!(output.contains(r#"style="color: blue""#), "{output}");
    Ok(())
}

#[test]
fn evaluates_inline_scripts_in_document_order() -> TestResult {
    let output = render(
        "<p id=state>Initial</p><script>document.getElementById('state').textContent = 'First';</script><script>const state = document.getElementById('state'); if (state.textContent !== 'First') throw new Error('order'); state.textContent = 'Second';</script>",
    )?;

    assert!(output.contains("Second"), "{output}");
    assert!(!output.contains("First"), "{output}");
    Ok(())
}

#[test]
fn evaluates_dom_creation_query_and_removal() -> TestResult {
    let output = render(
        "<p id=root></p><p id=obsolete>old</p><style>.note { font-weight: bold; }</style><script>const root = document.getElementById('root'); const note = document.createElement('span'); note.className = 'note'; note.textContent = 'new'; root.appendChild(note); document.querySelector('.note').style.color = 'purple'; document.getElementById('obsolete').remove();</script>",
    )?;

    assert!(
        output
            .contains(r#"<span class="note" style="font-weight: bold; color: purple">new</span>"#),
        "{output}"
    );
    assert!(!output.contains("obsolete"), "{output}");
    assert!(!output.contains(">old<"), "{output}");
    Ok(())
}

#[test]
fn applies_inner_html_without_executing_dynamically_inserted_scripts() -> TestResult {
    let output = render(
        "<div id=card>old</div><script>const card = document.getElementById('card'); card.innerHTML = '<span class=\"note\">new</span><script>throw new Error(\"dynamic\")<\\/script>'; if (!card.innerHTML.includes('new')) throw new Error('innerHTML');</script>",
    )?;

    assert!(
        output.contains(r#"<span class="note">new</span>"#),
        "{output}"
    );
    assert!(!output.contains("dynamic"), "{output}");
    assert!(!output.contains("old"), "{output}");
    Ok(())
}

#[test]
fn applies_inner_html_from_a_document_body_fragment() -> TestResult {
    let output = render(
        "<div id=card>old</div><script>document.getElementById('card').innerHTML = '<body><span class=note>replacement</span></body>';</script>",
    )?;

    assert!(
        output.contains(r#"<span class="note">replacement</span>"#),
        "{output}"
    );
    assert!(!output.contains("old"), "{output}");
    Ok(())
}

#[test]
fn rejects_scripts_that_cannot_be_evaluated_without_a_partial_snapshot() {
    let external = HtmlRenderer.render(&HtmlRenderInput {
        source: "<p>visible</p><script src=\"https://example.invalid/app.js\"></script>"
            .to_string(),
    });
    assert!(
        matches!(external, Err(HtmlRuntimeError::ExternalScript(source)) if source.contains("example.invalid"))
    );

    let exception = HtmlRenderer.render(&HtmlRenderInput {
        source: "<p>visible</p><script>throw new Error('boom')</script>".to_string(),
    });
    assert!(
        matches!(exception, Err(HtmlRuntimeError::JavaScriptException(message)) if message.contains("boom"))
    );
}

#[path = "html_dom_empty_tests.rs"]
mod dom_empty;
use dom_empty::render;
