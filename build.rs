use std::{env, error::Error, fs, path::Path};

const ROOT: &str = "src/renderer/backends/html_runtime/bootstrap";
const SOURCES: &str = include_str!("src/renderer/backends/html_runtime/bootstrap/sources.list");

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={ROOT}");
    let mut script = String::new();
    for name in SOURCES.lines() {
        let part = fs::read_to_string(Path::new(ROOT).join(name))?;
        script.push_str(script_body(name, &part)?);
    }
    let output = env::var_os("OUT_DIR").ok_or("missing Cargo output directory")?;
    fs::write(Path::new(&output).join("dom_bootstrap.js"), script)?;
    Ok(())
}

/* WHY: 個別に構文検査できる二つのオブジェクトを、既存のV8キャッシュと同じ一つの宣言に戻す。 */
fn script_body<'a>(name: &str, part: &'a str) -> Result<&'a str, &'static str> {
    match name {
        "07-element-properties.js" => part.strip_suffix("};\n").ok_or("invalid property list"),
        "08-element-methods.js" => part
            .strip_prefix("const __krrElementPrototype = {\n")
            .ok_or("invalid method list"),
        _ => Ok(part),
    }
}
