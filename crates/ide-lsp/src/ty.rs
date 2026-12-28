//! ty 1.5 checks PEP 696 defaults on TypeVar but skips TypeVarTuple and ParamSpec.
//! Keep the workaround in the same cancellable pull as the native version diagnostics.
use crate::{DocText, Running, Server, convert};
use ide_core::CancellationToken;
use lsp_types as lsp;
use serde_json::Value;
use std::ops::Bound;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

// Reject ordinary *args and **kwargs without parsing the document. Let the
// parser decide when a comment or line continuation separates the tokens.
fn may_have_defaults(src: &str) -> bool {
    src.contains('[')
        && src.contains('=')
        && memchr::memchr_iter(b'*', src.as_bytes()).any(|i| {
            let after = src[i + 1..].trim_start();
            let rest = after.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_' || !c.is_ascii());
            let suffix = rest.trim_start();
            (after.len() != rest.len() && suffix.starts_with('=') && !suffix.starts_with("=="))
                || suffix.starts_with('#')
                || suffix.starts_with("\\\n")
                || suffix.starts_with("\\\r\n")
        })
}

// Only supplement explicit targets. Inferring a version from the environment
// or an external config file is ty's responsibility.
fn targets_312(root: &Path, settings: &Value) -> bool {
    if settings["showSyntaxErrors"] == false || !settings["configurationFile"].is_null() {
        return false;
    }
    if let Some(target) = settings.pointer("/configuration/environment/python-version") {
        return target == "3.12";
    }
    let read = |path: &Path| -> Option<Value> {
        let meta = path.metadata().ok()?;
        if !meta.is_file() || meta.len() > ide_language::MAX_PARSE_BYTES as u64 {
            return None;
        }
        toml::from_str(&std::fs::read_to_string(path).ok()?).ok()
    };
    let config = root.join("ty.toml");
    let standalone = config.exists();
    if standalone {
        let Some(ty) = read(&config) else { return false };
        if let Some(target) = ty.pointer("/environment/python-version") {
            return target == "3.12";
        }
    }
    let Some(project) = read(&root.join("pyproject.toml")) else { return false };
    if !standalone && let Some(target) = project.pointer("/tool/ty/environment/python-version") {
        return target == "3.12";
    }
    let Some(requires) = project["project"]["requires-python"].as_str() else { return false };
    let Ok(versions) = requires.parse() else { return false };
    matches!(pep440_rs::release_specifiers_to_ranges(versions).bounding_range(),
        Some((Bound::Included(min) | Bound::Excluded(min), _)) if min.release().starts_with(&[3, 12]))
}

pub(crate) async fn check_defaults(
    server: &Server,
    run: &Running,
    text: &Arc<DocText>,
    items: &mut Vec<lsp::Diagnostic>,
    cancel: &CancellationToken,
    timeout: Duration,
) {
    let src = text.as_str();
    if cancel.is_cancelled()
        || timeout.is_zero()
        || src.len() > ide_language::MAX_PARSE_BYTES
        || !may_have_defaults(src)
        || src.contains("# /// script")
    {
        return;
    }
    let doc = text.clone();
    let stop = cancel.clone();
    let settings = crate::handler::all_settings(&server.effective_config());
    let root = server.root.clone();
    let check = tokio::task::spawn_blocking(move || {
        if stop.is_cancelled() || !targets_312(&root, &settings) {
            return None;
        }
        ide_syntax::python_312_variadic_defaults(doc.as_str(), &stop).ok()
    });
    let Ok(Ok(Some(errors))) = tokio::time::timeout(timeout, check).await else { return };
    if cancel.is_cancelled() {
        return;
    }
    let enc = run.caps.read().encoding;
    let code = lsp::NumberOrString::String("invalid-syntax".to_owned());
    for error in errors {
        let range = convert::lsp_range(text, enc, error.range);
        if items.iter().any(|d| d.code.as_ref() == Some(&code) && convert::ranges_overlap(d.range, range)) {
            continue;
        }
        items.push(lsp::Diagnostic {
            range,
            severity: Some(lsp::DiagnosticSeverity::ERROR),
            code: Some(code.clone()),
            source: Some("OpenIDEA".to_owned()),
            message: error.message,
            ..Default::default()
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_ordinary_arguments_but_accepts_multiline_type_parameter_declarations() {
        assert!(!may_have_defaults("def f(*args, **kwargs): return args[0] == 0"));
        assert!(!may_have_defaults("def f(*, x=[]): pass"));
        assert!(!may_have_defaults("if a * b == c[0]: x *= 2"));
        assert!(!may_have_defaults(r"pattern = r'[a-z].*\}'"));
        for declaration in [
            "class C[*Ts = *tuple[int]]: pass",
            "type A[T, ** P=[int]] = T",
            "def f[*变量 # default\n = *tuple[int]](): pass",
            "class C[** # name\n P = ...]: pass",
        ] {
            assert!(may_have_defaults(declaration), "{declaration}");
        }
    }

    #[test]
    fn uses_declared_targets_and_respects_server_overrides() {
        use serde_json::json;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let project = root.join("pyproject.toml");
        assert!(!targets_312(root, &Value::Null));
        for (constraint, expected) in
            [(">=3.12.1, <3.14", true), ("~=3.12", true), (">=3.12, !=3.12.*", false), ("<3.13", false)]
        {
            std::fs::write(&project, format!("[project]\nrequires-python = '{constraint}'")).unwrap();
            assert_eq!(targets_312(root, &Value::Null), expected, "{constraint}");
        }
        std::fs::write(&project, "[tool.ty.environment]\npython-version = '3.13'").unwrap();
        std::fs::write(root.join("ty.toml"), "[environment]\npython-version = '3.12'").unwrap();
        assert!(targets_312(root, &Value::Null));
        assert!(!targets_312(root, &json!({"showSyntaxErrors":false})));
        assert!(!targets_312(root, &json!({"configurationFile":"other.toml"})));
        assert!(!targets_312(root, &json!({"configuration":{"environment":{"python-version":"3.13"}}})));
    }
}
