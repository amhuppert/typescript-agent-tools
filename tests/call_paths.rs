//! End-to-end call comparisons against the check and launch fork.
mod support;
use serde_json::{Value, json};
use support::service::Service;

const ROOTS: &str = "import {prepareSource as prepare} from './barrel';
export function checkWorkflow(request: string) { return directSource(request, true); }
export function launchWorkflow(request: string) { return directSource(request, false); }
function directSource(request: string, check: boolean) {
    const prepared = prepareDefinition(request, check);
    if (check) return checkedResponse(prepared);
    return startLaunch(prepared);
}
function prepareDefinition(source: string, check: boolean) { return prepare(source); }
function checkedResponse(value: string) { return value; }
function startLaunch(value: string) { return value; }
";
const LIB: &str = "export function compileBind2(text: string) { return text; }
export function prepareSource(text: string) {
    const compiled = compileBind2(text);
    return prepareBindLaunch(compiled);
}
function prepareBindLaunch(result: string) { return result; }
export function otherCaller() { return compileBind2('old'); }
";

fn query(service: &Service, args: &[&str], code: i32) -> Value {
    let output = service.both(&[&["--call-paths", "--json"][..], args].concat());
    assert_eq!(output.status.code(), Some(code), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn the_two_routes_share_one_chain_but_keep_their_arguments_and_returns() {
    let service = Service::modules(&[
        ("route.ts", ROOTS),
        ("bind.ts", LIB),
        ("barrel.ts", "export {prepareSource} from './bind';"),
    ]);
    let args = ["checkWorkflow", "launchWorkflow", "--to", "compileBind2"];
    let doc = query(&service, &args, 0);
    assert_eq!(doc["outcome"], "complete");
    assert_eq!(doc["entries"][0]["reaches"], true);
    assert_eq!(doc["entries"][1]["reaches"], true);
    let calls = doc["paths"].as_array().unwrap();
    assert_eq!(calls.len(), 5, "{calls:?}");
    let site = |name: &str| calls.iter().find(|c| c["caller"] == name).unwrap();
    assert_eq!(
        site("checkWorkflow")["source"],
        "directSource(request, true)"
    );
    assert_eq!(
        site("launchWorkflow")["source"],
        "directSource(request, false)"
    );
    assert_eq!(site("directSource")["callee"], "prepareDefinition");
    assert_eq!(site("prepareDefinition")["callee"], "prepareSource");
    assert_eq!(site("prepareSource")["callee"], "compileBind2");
    assert_eq!(site("prepareSource")["location"]["file"], "bind.ts");
    assert_eq!(
        site("prepareSource")["location"]["start"],
        json!({"line":3,"column":22})
    );
    let side = doc["branches"].as_array().unwrap();
    for callee in ["checkedResponse", "startLaunch", "prepareBindLaunch"] {
        assert!(side.iter().any(|s| s["callee"] == callee), "{side:?}");
    }
    assert_eq!(doc["other_callers"][0]["caller"], "otherCaller");
    let output = service.both(&[&["--call-paths"][..], &args].concat());
    let text = String::from_utf8(output.stdout).unwrap();
    for item in [
        "if (check) return checkedResponse(prepared)",
        "startLaunch(prepared)",
        "bind.ts:3:22",
        "otherCaller",
    ] {
        assert!(text.contains(item), "{text}");
    }
    assert_eq!(text.matches("compileBind2(text)").count(), 1);
}

#[test]
fn unresolved_paths_do_not_discard_known_calls_or_certify_absence() {
    let service = Service::modules(&[
        (
            "app.ts",
            "export function entry(f: () => void) { known(); f(); }\nfunction known() {}",
        ),
        ("broken.ts", "export { hidden } from './missing';"),
    ]);
    let doc = query(&service, &["entry", "--to", "known"], 1);
    assert_eq!(doc["entries"][0]["reaches"], true);
    assert_eq!(doc["outcome"], "partial");
    assert!(
        doc["unknowns"]
            .as_array()
            .unwrap()
            .iter()
            .any(|site| site["source"] == "f()")
    );
    assert!(doc["coverage"]["gaps"].to_string().contains("missing"));
}

#[test]
fn cycles_nested_callables_and_other_callers_have_stable_locations() {
    let service = Service::modules(&[(
        "app.ts",
        "export function routes() {
    const check = () => go();
    function go() { if (false) check(); return target(); }
    return check;
}
function target() { return 1; }
function idle() {}
target();",
    )]);
    let args = ["routes.check", "app.ts:7:10", "--to", "target"];
    let full = query(&service, &args, 0);
    assert_eq!(full["entries"][0]["reaches"], true);
    assert_eq!(full["entries"][1]["reaches"], false);
    assert_eq!(full["paths"].as_array().unwrap().len(), 3);
    assert_eq!(full["other_callers"][0]["caller"], "<module>");
    assert_eq!(full["other_callers"][0]["caller_definition"], Value::Null);
    assert_eq!(
        full["paths"][0]["caller_definition"],
        full["entries"][0]["location"]
    );
    for limit in ["3", "4", "5", "all"] {
        let doc = query(&service, &[&args[..], &["--limit", limit]].concat(), 0);
        if limit == "3" {
            assert_eq!(doc["display"]["results"], json!({"total":4,"returned":3}));
            assert_eq!(doc["other_callers"], json!([]));
            let next = doc["display"]["next"]["argv"].as_array().unwrap();
            assert!(
                next.windows(2)
                    .any(|pair| pair[0] == "--limit" && pair[1] == "all")
            );
        } else {
            assert_eq!(doc, full);
        }
    }
}

#[test]
fn multiple_callees_keep_a_possible_target_and_cannot_prove_absence() {
    let service = Service::modules(&[(
        "app.ts",
        "export function entry(x:boolean) { (x ? a : b)(); }
function a(){}
function b(){}
function c(){}",
    )]);
    let doc = query(&service, &["entry", "--to", "b"], 1);
    assert_eq!(doc["paths"][0]["uncertain"], true);
    assert_eq!(doc["unknowns"][0]["reason"], "multiple_targets");
    assert_eq!(doc["branches"][0]["callee"], "a");
    let none = query(&service, &["entry", "--to", "c"], 1);
    assert_eq!(none["outcome"], "partial");
    assert_eq!(none["paths"], json!([]));
    assert_eq!(none["entries"][0]["reaches"], false);
    assert_eq!(none["unknowns"], doc["unknowns"]);
}

#[test]
fn a_positional_retry_resolves_the_ambiguous_entry_without_choosing_for_the_user() {
    let service = Service::modules(&[
        (
            "a.ts",
            "export function entry(){target()}\nexport function target(){}",
        ),
        ("b.ts", "export function entry(){}"),
    ]);
    let miss = query(&service, &["entry", "--to", "absent"], 1);
    assert_eq!(miss["outcome"], "not_found");
    let ambiguous = query(&service, &["entry", "--to", "target", "--limit", "1"], 1);
    assert_eq!(ambiguous["outcome"], "ambiguous");
    assert_eq!(ambiguous["display"]["candidates"]["total"], 2);
    let hit = query(&service, &["a.ts:1:17", "--to", "a.ts:2:17"], 0);
    assert_eq!(hit["entries"][0]["reaches"], true);
    let other = query(&service, &["b.ts:1:17", "--to", "target"], 0);
    assert_eq!(other["entries"][0]["reaches"], false);
    assert_eq!(other["other_callers"][0]["location"]["file"], "a.ts");
    for args in [
        &["--to", "target"][..],
        &["entry"],
        &["a.ts:0:1", "--to", "target"],
        &["entry", "--to", "target", "--to", "absent"],
    ] {
        let output = service.run(&[&["--call-paths"][..], args].concat());
        assert_eq!(output.status.code(), Some(2), "{output:?}");
    }
}

#[test]
fn long_source_previews_cut_at_character_boundaries_without_changing_coordinates() {
    for bytes in [511, 512, 513] {
        let expr = format!("f('{}é')", "x".repeat(bytes - 7));
        assert_eq!(expr.len(), bytes);
        let app = format!("function f(s:string){{}}\nfunction entry(){{\n{expr};\n}}");
        let service = Service::modules(&[("app.ts", &app)]);
        let doc = query(&service, &["entry", "--to", "f"], 0);
        let site = &doc["paths"][0];
        let source = site["source"].as_str().unwrap();
        assert_eq!(source.ends_with('…'), bytes > 512);
        assert_eq!(
            site["location"]["end"]["column"],
            expr.encode_utf16().count() + 1
        );
    }
    let app = format!(
        "function f(s:string){{}}\nfunction entry(){{\n{}/*é*/ f('{}é');\n}}",
        " ".repeat(127),
        "x".repeat(508)
    );
    let service = Service::modules(&[("app.ts", &app)]);
    let doc = query(&service, &["entry", "--to", "f"], 0);
    let site = &doc["paths"][0];
    assert_eq!(
        site["source"].as_str().unwrap(),
        format!("f('{}…", "x".repeat(508))
    );
    assert_eq!(site["prefix"], "/*é*/ ");
}

#[test]
fn callbacks_are_dispatches_and_short_circuits_and_summaries_are_not_unknowns() {
    let service = Service::modules(&[(
        "app.ts",
        "class Check{}
function entry(x:unknown){
    const absent=null;
    absent?.();
    const a=['x'];
    a.push('y');
    if(x instanceof Check) return a.map(target);
    return Array.from(a,target);
}
function target(s:string){return s;}",
    )]);
    std::fs::write(service.fixture.path("tsconfig.json"),r#"{"compilerOptions":{"lib":["esnext"],"target":"ESNext","module":"esnext","moduleResolution":"bundler","strict":true}}"#).unwrap();
    let doc = query(&service, &["entry", "--to", "target"], 0);
    assert_eq!(doc["entries"][0]["reaches"], true);
    assert_eq!(doc["paths"].as_array().unwrap().len(), 2);
    assert_eq!(doc["unknowns"], json!([]));
}

#[test]
fn selections_include_handlers_constructors_and_aliases_in_both_directions() {
    let service=Service::modules(&[("app.ts","export function createRunRouteHandlers() {
        return {checkWorkflow:(x:string)=>compileBind2(x),launchWorkflow(x:string){return compileBind2(x)}};
    }
    export class Bind { constructor(){compileBind2('x')} static compile(text:string){return compileBind2(text);} }
    namespace NS { export function compile(x:string){return compileBind2(x);} } import alias=NS.compile;
    function compileBind2(x:string){return x;}
    export function use(){return alias('x');}")]);
    for entry in [
        "createRunRouteHandlers.checkWorkflow",
        "createRunRouteHandlers.launchWorkflow",
        "app.ts:4:25",
        "alias",
    ] {
        let doc = query(&service, &[entry, "--to", "compileBind2"], 0);
        assert_eq!(doc["entries"][0]["reaches"], true, "{entry} {doc}");
    }
    assert_eq!(
        query(&service, &["use", "--to", "alias"], 0)["entries"][0]["reaches"],
        true
    );
    let service = Service::modules(&[
        (
            "app.ts",
            "export function entry(){} export {default as compile} from './lib';",
        ),
        ("lib.ts", "export default function (x:string){return x;}"),
    ]);
    let doc = query(&service, &["entry", "--to", "compile"], 0);
    assert_eq!(doc["entries"][0]["reaches"], false);
}

#[test]
fn selecting_a_broken_import_reports_the_module() {
    let service = Service::modules(&[(
        "app.ts",
        "import {f as compile} from './missing'; export function entry(){compile()}",
    )]);
    let out = service.both(&["--call-paths", "entry", "--to", "compile"]);
    assert!(!out.status.success());
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("./missing"),
        "{out:?}"
    );
}
