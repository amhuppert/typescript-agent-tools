//! Value-flow answers are a function of the request and the input
//! (`docs/flow-design.md` Part V, "Algorithm, resources and failure
//! semantics" and "Interface"): repeated runs give byte-identical answers,
//! directly and through the service. The input is the one that varied before
//! `docs/value-flow-determinism-evidence.md`. The widened key `kw` makes one
//! deferred write per candidate key of class `A` at line 5, all with the same
//! location and reason, so the answer keeps one of their messages. Which one
//! depended on the iteration order of a `HashSet`, and so on the per-instance
//! random hash keys.
//!
//! Repetition count: before the fix, about one run in four kept the minority
//! message (see the evidence document for the measured rate). With
//! probability `p` of the minority message, all `RUNS` answers agree with
//! probability `p^RUNS + (1 - p)^RUNS`; for `p >= 0.2` and 64 runs that is
//! below 1e-6. Every `HashSet` and `HashMap` instance draws fresh keys, so
//! repeated requests in one process vary as much as separate processes do.
mod support;
use support::service::Service;
use typescript_parser::types::TypeQuery;
use typescript_parser::value_flow::{Direction, ValueFlowAnswer, ValueFlowRequest};

const RUNS: usize = 64;
const CONFIG: &str = r#"{"compilerOptions":{"noLib":true,"target":"ESNext","module":"ESNext","strict":true},"files":["main.ts"]}"#;
const SOURCE: &str = r#"class A {}
let kw = "name";
kw = "length";
const v2 = {tag: "v2"};
(A as any)[kw] = v2;
"#;
/// The defined answer keeps the message of the first candidate key in key
/// order (`length` < `name` < `prototype`): the special-descriptor write.
const KEPT: &str = "writes to function name/length or legacy caller/arguments have special descriptor semantics; their effects are deferred";

fn files() -> [(&'static str, &'static str); 2] {
    [("tsconfig.json", CONFIG), ("main.ts", SOURCE)]
}

/// Distinct answers with how often each occurred, for the failure message.
fn tally(answers: &[String]) -> Vec<(usize, &str)> {
    let mut distinct: Vec<(usize, &str)> = Vec::new();
    for answer in answers {
        match distinct.iter_mut().find(|(_, seen)| *seen == answer) {
            Some((count, _)) => *count += 1,
            None => distinct.push((1, answer)),
        }
    }
    distinct
}

#[test]
fn a_widened_key_with_several_deferred_writes_gives_one_answer_on_every_run() {
    let fixture = support::module_fixture(&files());
    let project = fixture.load();
    let answers: Vec<String> = (0..RUNS)
        .map(|_| {
            let answer = project
                .value_flow(ValueFlowRequest {
                    query: TypeQuery::Name {
                        name: "v2".into(),
                        file: None,
                    },
                    direction: Direction::Sinks,
                    returns: false,
                })
                .unwrap();
            serde_json::to_string(&answer).unwrap()
        })
        .collect();
    let distinct = tally(&answers);
    assert_eq!(
        distinct.len(),
        1,
        "{} distinct answers in {RUNS} runs, with counts {:?}:\n{}",
        distinct.len(),
        distinct.iter().map(|(count, _)| count).collect::<Vec<_>>(),
        distinct
            .iter()
            .map(|(_, answer)| *answer)
            .collect::<Vec<_>>()
            .join("\n")
    );
    let answer: ValueFlowAnswer = project
        .value_flow(ValueFlowRequest {
            query: TypeQuery::Name {
                name: "v2".into(),
                file: None,
            },
            direction: Direction::Sinks,
            returns: false,
        })
        .unwrap();
    let ValueFlowAnswer::Selected(result) = answer else {
        panic!("expected runtime relationships, got {answer:?}");
    };
    // The store also has `external_code` unknowns at line 5 (the
    // `__proto__` candidate and the call); only this reason's message varied.
    let messages: Vec<_> = result
        .coverage
        .unknowns
        .iter()
        .filter(|unknown| {
            unknown.location.start.line == 5 && unknown.reason == "unsupported_semantic_form"
        })
        .map(|unknown| unknown.message.as_str())
        .collect();
    assert_eq!(messages, [KEPT], "{result:?}");
}

#[test]
fn direct_and_service_answers_are_byte_identical_on_every_run() {
    // One service process answers every request; each direct request is a
    // fresh process. `Service::both` asserts that each pair is identical.
    let service = Service::modules(&files()[1..]);
    std::fs::write(service.fixture.path("tsconfig.json"), CONFIG).unwrap();
    let args = ["--value-flow", "--json", "--name", "v2", "--sinks"];
    let answers: Vec<String> = (0..RUNS)
        .map(|_| String::from_utf8(service.both(&args).stdout).unwrap())
        .collect();
    let distinct = tally(&answers);
    assert_eq!(
        distinct.len(),
        1,
        "{} distinct answers in {RUNS} runs, with counts {:?}",
        distinct.len(),
        distinct.iter().map(|(count, _)| count).collect::<Vec<_>>()
    );
    assert!(answers[0].contains(KEPT), "{}", answers[0]);
}
