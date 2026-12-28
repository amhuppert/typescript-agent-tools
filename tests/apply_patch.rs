//! The patch command, through the same executable that will apply its plans.
mod support;

use serde_json::Value;
use std::fs;
use std::io::Write;
use std::process::{Command, Output, Stdio};
use support::Fixture;

fn run(f: &Fixture, args: &[&str], input: &str, exit: i32) -> String {
    let mut child = Command::new(env!("CARGO_BIN_EXE_tsparse"))
        .args(args)
        .current_dir(&f.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let Output {
        status,
        stdout,
        stderr,
    } = child.wait_with_output().unwrap();
    let (out, err) = (
        String::from_utf8(stdout).unwrap(),
        String::from_utf8(stderr).unwrap(),
    );
    assert_eq!(status.code(), Some(exit), "{args:?}\n{out}\n{err}");
    if exit == 0 || args.contains(&"--json") {
        if !args.contains(&"--show") {
            assert!(err.is_empty(), "{err}");
        }
        out
    } else {
        assert!(out.is_empty(), "{out}");
        err
    }
}

fn patch(f: &Fixture, body: &str, exit: i32) -> String {
    run(
        f,
        &["--apply-patch", "-"],
        &format!("*** Begin Patch\n{body}\n*** End Patch\n"),
        exit,
    )
}

const HOST: &str = "function one() {\n  return 1;\n}\nfunction two() {\n  return 1;\n}\n";

#[test]
fn changed_rows_name_the_new_source_and_select_it_again() {
    let f = Fixture::new(&[("host.ts", HOST), ("notes.md", "old")]);
    let text = patch(
        &f,
        "*** Update File: host.ts
@@ one
-  return 1;
+  // changed
+  return 2;
*** Update File: notes.md
-old
+new
*** Update File: host.ts
@@ 5
-  return 1;
+  return 3;",
        0,
    );
    assert!(text.contains("host.ts:2:3 one +2 -1"), "{text}");
    assert!(text.contains("host.ts:6:3 two +1 -1"), "{text}");
    assert!(text.contains("notes.md:1:1 +1 -1 not checked"), "{text}");
    assert!(
        text.ends_with("applied: 3 changes in 2 files; syntax ok; 1 file not checked\n"),
        "{text}"
    );
    assert_eq!(fs::read_to_string(f.path("notes.md")).unwrap(), "new");
    let shown = run(&f, &["--show", "-"], &text, 0);
    for want in ["function one()", "return 2;", "function two()", "return 3;"] {
        assert!(shown.contains(want), "{shown}");
    }
}

#[test]
fn failures_share_one_verdict_and_leave_every_file_alone() {
    let f = Fixture::new(&[
        ("host.ts", HOST),
        ("b.ts", "const b = 0;\n"),
        ("c.md", "ok"),
    ]);
    let text = patch(
        &f,
        "*** Update File: host.ts
@@
-  return 1;
+  return 2;
@@ two
 function two() {
-  return 9;
+  return 1;
 }
*** Add File: host.md
+ok
*** Add File: c.md
+oops
*** Update File: b.ts
@@
-const b = 0;
+const b = ;",
        1,
    );
    for want in [
        "ambiguous",
        "@@ one",
        "@@ two",
        "already",
        "exists",
        "b.ts:1:",
        "syntax",
        "change 5",
    ] {
        assert!(text.contains(want), "{want}: {text}");
    }
    assert!(
        text.ends_with("unchanged: 4 of 5 changes do not apply; nothing was written\n"),
        "{text}"
    );
    assert_eq!(fs::read_to_string(f.path("host.ts")).unwrap(), HOST);
    assert!(!f.path("host.md").exists());
    assert_eq!(fs::read_to_string(f.path("c.md")).unwrap(), "ok");
    assert_eq!(
        fs::read_to_string(f.path("b.ts")).unwrap(),
        "const b = 0;\n"
    );
}

#[test]
fn ordered_matches_eof_and_trailing_space_preserve_the_rest_byte_for_byte() {
    let f = Fixture::new(&[("x.md", "\u{feff}maybe\r\nbegin  \r\nmaybe\r\nnext\r\nmaybe")]);
    patch(
        &f,
        "*** Update File: x.md
@@
 begin
+now
@@
-maybe
+yes
@@
-next
+later
@@
-maybe
+done
*** End of File",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "\u{feff}maybe\r\nbegin  \r\nnow\r\nyes\r\nlater\r\ndone"
    );
    patch(&f, "*** Update File: x.md\n@@\n+after", 0);
    assert!(
        fs::read_to_string(f.path("x.md"))
            .unwrap()
            .ends_with("done\r\nafter")
    );
}

#[test]
fn a_name_or_declaration_header_cannot_change_a_neighbour() {
    let f = Fixture::new(&[("host.ts", HOST)]);
    for header in ["one", "function one() {"] {
        let text = patch(
            &f,
            &format!(
                "*** Update File: host.ts\n@@ {header}\n-  return 1;\n+}}\n+function extra() {{"
            ),
            1,
        );
        assert!(
            text.contains("outside") && !text.contains("bare @@"),
            "{text}"
        );
        assert_eq!(fs::read_to_string(f.path("host.ts")).unwrap(), HOST);
    }
}

const SUITE: &str = "describe(\"suite\", () => {
  it(\"first\", () => {
    run();
  });

  it(\"next\", () => {
    run();
  });
});
";

#[test]
fn a_change_beside_a_test_suggests_a_bare_header_that_works() {
    for (change, reason) in [
        (
            "   });\n \n+  it(\"x\", () => {});\n+\n   it(\"next\", () => {",
            "at line 4",
        ),
        (
            "+  it(\"x\", () => {});\n+\n   it(\"first\", () => {",
            "outside",
        ),
    ] {
        let f = Fixture::new(&[("x.ts", SUITE)]);
        let body = format!("*** Update File: x.ts\n@@ first\n{change}");
        let text = patch(&f, &body, 1);
        assert!(
            text.contains(reason)
                && text.contains("it(\"first\"")
                && text.contains("bare @@")
                && !text.contains("closest"),
            "{text}"
        );
        assert_eq!(fs::read_to_string(f.path("x.ts")).unwrap(), SUITE);
        patch(&f, &body.replace("@@ first", "@@"), 0);
        assert!(
            fs::read_to_string(f.path("x.ts"))
                .unwrap()
                .contains("it(\"x\"")
        );
    }
}

#[test]
fn a_patch_can_select_a_suite_by_its_outline_line() {
    let f = Fixture::new(&[("x.ts", SUITE)]);
    let shown = run(&f, &["--show", "x.ts:1"], "", 1);
    assert!(
        shown.contains("no declaration, test or hook covers this line"),
        "{shown}"
    );
    patch(
        &f,
        "*** Update File: x.ts\n@@ 1\n-  it(\"next\", () => {\n+  it(\"last\", () => {",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.ts")).unwrap(),
        SUITE.replace("next", "last")
    );
}

#[test]
fn patch_plans_check_absence_deletions_and_exact_replay() {
    let f = Fixture::new(&[
        ("host.ts", HOST),
        ("old.js", "bad(\n"),
        (
            "p",
            "*** Begin Patch
*** Update File: host.ts
*** Move to: dst/moved.ts
@@ two
-  return 1;
+  return 2;
*** Delete File: old.js
*** Add File: new.ts
+export const a = 1;
*** End Patch",
        ),
    ]);
    let result = run(
        &f,
        &["--apply-patch", "p", "--plan", "saved", "--json"],
        "",
        0,
    );
    let doc: Value = serde_json::from_str(&result).unwrap();
    assert_eq!(doc["changes"].as_array().unwrap().len(), 3);
    assert!(result.contains("@@ "), "{result}");
    assert!(!f.path("new.ts").exists() && !f.path("dst").exists());
    let mut plan: Value = serde_json::from_slice(&fs::read(f.path("saved")).unwrap()).unwrap();
    assert_eq!(plan["version"], 2);
    plan["files"][0]["proposed"] = "bad".into();
    fs::write(f.path("forged"), plan.to_string()).unwrap();
    let refused = run(&f, &["--apply", "forged", "--json"], "", 1);
    assert!(refused.contains("Replay"), "{refused}");
    for (file, bytes) in [("new.ts", "mine"), ("old.js", "newer")] {
        fs::write(f.path(file), bytes).unwrap();
        let why = run(&f, &["--apply", "saved", "--json"], "", 1);
        assert!(why.contains("Stale"), "{why}");
        assert_eq!(fs::read_to_string(f.path(file)).unwrap(), bytes);
        assert_eq!(fs::read_to_string(f.path("host.ts")).unwrap(), HOST);
        assert!(!f.path("dst").exists());
        if file == "new.ts" {
            fs::remove_file(f.path(file)).unwrap();
        } else {
            fs::write(f.path(file), "bad(\n").unwrap();
        }
    }
    let applied = run(&f, &["--apply", "saved"], "", 0);
    for want in [
        "host.ts moved to dst/moved.ts +1 -1",
        "old.js deleted -1",
        "new.ts added +1",
        "applied: 3 changes in 3 files",
    ] {
        assert!(applied.contains(want), "{applied}");
    }
    assert!(!f.path("host.ts").exists() && !f.path("old.js").exists());
    assert_eq!(
        fs::read_to_string(f.path("new.ts")).unwrap(),
        "export const a = 1;\n"
    );
    assert_eq!(
        fs::read_to_string(f.path("dst/moved.ts")).unwrap(),
        HOST.replace("two() {\n  return 1", "two() {\n  return 2")
    );
}

#[test]
fn grammar_reports_a_patch_line() {
    let f = Fixture::new(&[("host.ts", HOST)]);
    let malformed = patch(&f, "*** Update File: host.ts\n@@\nbad", 2);
    assert!(
        malformed.contains("patch line 4") && malformed.contains("expected"),
        "{malformed}"
    );
    assert_eq!(fs::read_to_string(f.path("host.ts")).unwrap(), HOST);
}

#[test]
fn a_source_line_and_test_title_narrow_the_search_but_a_collision_refuses() {
    let f = Fixture::new(&[
        (
            "a.test.ts",
            "test('uses store', () => {\n  run();\n});\ntest('saves state', () => {\n  run();\n});\n",
        ),
        ("b.ts", "const start = 1;\nstart\nconst next = 2;\n"),
        ("x.md", "before\nagain\nafter\nagain\n"),
    ]);
    let output = patch(
        &f,
        "*** Update File: b.ts\n@@ start\n-const next = 2;\n+const next = 3;",
        1,
    );
    assert!(output.contains("ambiguous"), "{output}");
    let result = patch(
        &f,
        "*** Update File: a.test.ts
@@ saves state
-  run();
+  save();
*** Update File: x.md
@@ after
-again
+done",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "before\nagain\nafter\ndone\n"
    );
    let shown = run(&f, &["--show", "-"], &result, 0);
    assert!(
        shown.contains("save();") && !shown.contains("run();"),
        "{shown}"
    );
}

#[test]
fn exact_beats_trailing_and_a_broken_file_can_be_repaired() {
    let f = Fixture::new(&[("x.md", "a  \na\n"), ("a.ts", "function a( {\n")]);
    let result = patch(
        &f,
        "*** Update File: a.ts\n@@ a\n-function a( {\n+function a() {}",
        1,
    );
    assert!(result.contains("parses"), "{result}");
    let result = patch(
        &f,
        "*** Update File: x.md\n-a\n+b\n*** Update File: a.ts\n@@\n-function a( {\n+function a() {}",
        0,
    );
    assert_eq!(fs::read_to_string(f.path("x.md")).unwrap(), "a  \nb\n");
    assert_eq!(
        fs::read_to_string(f.path("a.ts")).unwrap(),
        "function a() {}\n"
    );
    assert!(result.contains("syntax ok"), "{result}");
    let output = patch(
        &f,
        "*** Update File: a.ts\n@@\n-function a() {}\n+function a() {}",
        0,
    );
    assert!(output.starts_with("no change"), "{output}");
}

#[test]
fn misses_mark_actual_lines_and_share_one_budget() {
    for n in [99, 100, 101] {
        let source = (1..=n).map(|i| format!("line {i}\n")).collect::<String>();
        let f = Fixture::new(&[("x.md", &source)]);
        let section = |from, to| {
            (from..=to)
                .map(|i| {
                    if i == 7 || i == 62 {
                        "-wrong".into()
                    } else {
                        format!(" line {i}")
                    }
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        let body = format!(
            "*** Update File: x.md\n@@\n{}\n@@\n{}",
            section(1, 50),
            section(51, n)
        );
        let result = patch(&f, &body, 1);
        assert!(
            result.contains("! 7 | line 7") && result.contains("! 62 | line 62"),
            "{result}"
        );
        assert_eq!(
            result.lines().filter(|s| s.contains(" | ")).count(),
            n.min(100),
            "{result}"
        );
        assert_eq!(result.contains("more source lines"), n > 100, "{result}");
    }
}

#[test]
fn whitespace_matching_does_not_relax_indentation_or_rewrite_context() {
    let f = Fixture::new(&[("x.md", "item\n  body\nlast\n")]);
    let result = patch(
        &f,
        "*** Update File: x.md\n@@\n item\n-body\n+changed\n last",
        1,
    );
    assert!(result.contains("! 2 |   body"), "{result}");
    let result = patch(
        &f,
        "*** Update File: x.md\n@@\n item\n   body\n-wrong\n+changed",
        1,
    );
    assert!(result.contains("! 3 | last"), "{result}");
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "item\n  body\nlast\n"
    );
}

#[test]
fn each_bad_change_in_a_file_is_reported_once_even_when_parsing_stops_early() {
    let f = Fixture::new(&[("x.ts", "const a = 1;\nconst b = 2;\n")]);
    let refusal = patch(
        &f,
        "*** Update File: x.ts\n@@\n-const a = 1;\n+const a = ;\n@@\n-const b = 2;\n+const b = ;",
        1,
    );
    assert!(
        refusal.contains("x.ts:1:") && refusal.contains("x.ts:2:") && refusal.contains("2 of 2"),
        "{refusal}"
    );
    assert_eq!(
        fs::read_to_string(f.path("x.ts")).unwrap(),
        "const a = 1;\nconst b = 2;\n"
    );
}

#[test]
fn an_ambiguity_offers_only_headers_that_select_their_own_change() {
    let f = Fixture::new(&[(
        "x.ts",
        "class A {\n  static run() {\n    work();\n  }\n  run() {\n    work();\n  }\n}\n",
    )]);
    let change = "-    work();\n+    done();";
    let refusal = patch(&f, &format!("*** Update File: x.ts\n@@\n{change}"), 1);
    for line in [3, 6] {
        assert!(refusal.contains(&format!("@@ {line}")), "{refusal}");
    }
    let result = patch(&f, &format!("*** Update File: x.ts\n@@ 6\n{change}"), 0);
    let shown = run(&f, &["--show", "-"], &result, 0);
    assert!(
        shown.contains("done();") && !shown.contains("static run"),
        "{shown}"
    );
    let f = Fixture::new(&[("x.ts", "function one() {\n  work();\n  work();\n}\n")]);
    let refusal = patch(&f, "*** Update File: x.ts\n@@\n-  work();\n+  done();", 1);
    assert!(
        refusal.contains("more context") && !refusal.contains("@@ one"),
        "{refusal}"
    );
}

#[test]
fn names_require_context_and_javascript_is_always_plain_text() {
    let f = Fixture::new(&[("x.js", HOST), ("x.ts", HOST)]);
    let refusal = patch(
        &f,
        "*** Update File: x.ts\n@@ one\n+  done();\n*** Update File: x.js\n@@ two\n-  return 1;\n+  work();",
        1,
    );
    assert!(
        refusal.contains("context") && refusal.contains("2 of 2"),
        "{refusal}"
    );
    let result = patch(&f, "*** Update File: x.js\n@@\n+broken(", 0);
    assert!(
        result.contains("1 file not checked") && !result.contains("syntax ok"),
        "{result}"
    );
    assert_eq!(
        fs::read_to_string(f.path("x.js")).unwrap(),
        format!("{HOST}broken(\n")
    );
}

#[test]
fn a_patch_cannot_create_its_target_as_a_plan_or_output() {
    let f = Fixture::new(&[]);
    for flag in ["--plan", "-o"] {
        let result = run(
            &f,
            &["--apply-patch", "-", flag, "a.md"],
            "*** Begin Patch\n*** Add File: ./a.md\n+text\n*** End Patch",
            2,
        );
        assert!(result.contains("usage.output"), "{result}");
        assert!(!f.path("a.md").exists());
    }
}

#[test]
fn a_scoped_change_may_use_surrounding_context_but_may_not_edit_it() {
    let f = Fixture::new(&[("x.ts", "const a = 1;\nconst b = 2;\nconst c = 3;\n")]);
    let result = patch(
        &f,
        "*** Update File: x.ts\n@@ b\n const a = 1;\n-const b = 2;\n+const b = 4;\n const c = 3;",
        0,
    );
    assert!(result.contains("x.ts:2:1 b +1 -1"), "{result}");
    let refused = patch(
        &f,
        "*** Update File: x.ts\n@@ b\n const b = 4;\n-const c = 3;\n+const c = 0;",
        1,
    );
    assert!(
        refused.contains("at line 2") && refused.contains("bare @@"),
        "{refused}"
    );
    assert_eq!(
        fs::read_to_string(f.path("x.ts")).unwrap(),
        "const a = 1;\nconst b = 4;\nconst c = 3;\n"
    );
}

#[test]
fn adjacent_changes_can_share_unchanged_context() {
    let f = Fixture::new(&[("x.md", "red\ngreen\nblue\n")]);
    patch(
        &f,
        "*** Update File: x.md\n@@\n-red\n+pink\n green\n@@\n green\n-blue\n+sky",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "pink\ngreen\nsky\n"
    );
}

#[test]
fn a_row_does_not_name_the_previous_declaration_on_the_same_line() {
    let f = Fixture::new(&[("x.ts", "const a = 1; const b = 2;\n")]);
    let result = patch(
        &f,
        "*** Update File: x.ts\n@@ b\n-const a = 1; const b = 2;\n+const a = 1; const b = 3;",
        0,
    );
    assert!(result.contains(" b +1 -1"), "{result}");
    let shown = run(&f, &["--show", "-"], &result, 0);
    assert!(
        shown.contains("const b = 3;") && !shown.contains("const a"),
        "{shown}"
    );
}

#[test]
fn a_repeated_selector_also_lists_places_to_retry() {
    let f = Fixture::new(&[(
        "x.ts",
        "class A {\n  run() {\n    work();\n  }\n}\nclass B {\n  run() {\n    work();\n  }\n}\n",
    )]);
    let result = patch(
        &f,
        "*** Update File: x.ts\n@@ run\n-    work();\n+    done();",
        1,
    );
    assert!(
        result.contains("@@ A.run") && result.contains("@@ B.run"),
        "{result}"
    );
    assert!(
        !fs::read_to_string(f.path("x.ts"))
            .unwrap()
            .contains("done()")
    );
}

#[test]
fn whitespace_around_file_markers_including_after_an_end_of_file_is_not_context() {
    let f = Fixture::new(&[("x.md", "red\nblue\n")]);
    run(
        &f,
        &["--apply-patch", "-"],
        "  *** Begin Patch  \n *** Update File: x.md \n@@  \n-blue\n+green\n *** End of File \n\n *** End Patch  \n",
        0,
    );
    assert_eq!(fs::read_to_string(f.path("x.md")).unwrap(), "red\ngreen\n");
}

#[test]
fn insertion_hints_accept_the_inserted_member_in_the_enclosing_class() {
    let original = "class A {\n  value = 1;\n}\nclass B {\n  value = 1;\n}\n";
    let change = "+  other = 2;\n   value = 1;";
    let f = Fixture::new(&[("x.ts", original)]);
    let result = patch(&f, &format!("*** Update File: x.ts\n@@\n{change}"), 1);
    for name in ["A", "B"] {
        let header = format!("@@ {name}");
        assert!(
            result.lines().any(|line| line.ends_with(&header)),
            "{result}"
        );
        let f = Fixture::new(&[("x.ts", original)]);
        patch(&f, &format!("*** Update File: x.ts\n{header}\n{change}"), 0);
        let start = format!("class {name} {{\n");
        assert_eq!(
            fs::read_to_string(f.path("x.ts")).unwrap(),
            original.replace(&start, &format!("{start}  other = 2;\n"))
        );
    }
}

#[test]
fn named_changes_own_the_comments_immediately_above_the_declaration() {
    let f = Fixture::new(&[(
        "x.ts",
        "/** old */\n// obsolete\nexport class A {\n  run() {}\n}\n",
    )]);
    let rows = patch(
        &f,
        "*** Update File: x.ts
@@ A
-/** old */
-// obsolete
+/** new */
@@ A.run
+  /** Go. */
   run() {}",
        0,
    );
    assert!(
        rows.contains("x.ts:1:1 A +1 -2") && rows.contains("x.ts:3:3 A.run +1 -0"),
        "{rows}"
    );
    // An enclosing class subsumes its methods in a multi-selection.
    let method = rows.lines().nth(1).unwrap();
    let shown = run(&f, &["--show", "-"], method, 0);
    assert!(
        shown.contains("run()") && !shown.contains("class A"),
        "{shown}"
    );
    assert_eq!(
        fs::read_to_string(f.path("x.ts")).unwrap(),
        "/** new */\nexport class A {\n  /** Go. */\n  run() {}\n}\n"
    );
}

#[test]
fn a_second_selector_is_resolved_inside_the_first() {
    let f = Fixture::new(&[(
        "x.ts",
        "const a = {\n  queryKey: 1,\n};\nconst b = {\n  queryKey: 1,\n};\n",
    )]);
    patch(
        &f,
        "*** Update File: x.ts\n@@ b\n@@ queryKey\n-  queryKey: 1,\n+  queryKey: 2,",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.ts")).unwrap(),
        "const a = {\n  queryKey: 1,\n};\nconst b = {\n  queryKey: 2,\n};\n"
    );
}

#[test]
fn an_end_of_line_change_keeps_a_selectable_import() {
    let f = Fixture::new(&[("x.ts", "import { x } from './lib';\n")]);
    let result = patch(
        &f,
        "*** Update File: x.ts\n-import { x } from './lib';\n+import { x } from './lib'; // used",
        0,
    );
    assert!(result.starts_with("x.ts:1:1 "), "{result}");
    let shown = run(&f, &["--show", "-"], &result, 0);
    assert!(shown.contains("import { x } from './lib';"), "{shown}");
}

#[test]
fn diff_headers_prefixed_by_a_space_are_context() {
    let f = Fixture::new(&[("x.md", "@@ -1 +1 @@\nold\n@@ -2 +2 @@\nold\n")]);
    patch(
        &f,
        "*** Update File: x.md\n@@\n @@ -1 +1 @@\n-old\n+new\n @@ -2 +2 @@",
        0,
    );
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "@@ -1 +1 @@\nnew\n@@ -2 +2 @@\nold\n"
    );
}

#[test]
fn unique_changes_can_run_backwards_and_rows_follow_the_new_lines() {
    let f = Fixture::new(&[("x.md", "green\nred\ngreen\nblue\n")]);
    let ambiguous = patch(
        &f,
        "*** Update File: x.md\n@@\n-blue\n+sky\n@@\n-red\n+pink\n@@\n-green\n+mint",
        1,
    );
    assert!(
        ambiguous.contains("change 3: ambiguous") && ambiguous.contains("1 of 3"),
        "{ambiguous}"
    );
    let result = patch(
        &f,
        "*** Update File: x.md\n@@\n-blue\n+sky\n@@\n-red\n+pink\n+rose",
        0,
    );
    assert!(result.contains("x.md:5:1 +1 -1"), "{result}");
    assert_eq!(
        fs::read_to_string(f.path("x.md")).unwrap(),
        "green\npink\nrose\ngreen\nsky\n"
    );
}

#[test]
fn overlap_identifies_the_other_change() {
    let f = Fixture::new(&[("x.md", "one\ntwo\n")]);
    let result = patch(
        &f,
        "*** Update File: x.md\n@@\n-one\n-two\n+both\n@@\n-two\n+second",
        1,
    );
    assert!(result.contains("overlaps change 1"), "{result}");
    assert_eq!(fs::read_to_string(f.path("x.md")).unwrap(), "one\ntwo\n");
}

#[test]
fn a_miss_finds_and_marks_the_line_with_different_indentation() {
    let f = Fixture::new(&[("x.md", "  unrelated\na\nb\nc\n    target\n")]);
    let result = patch(&f, "*** Update File: x.md\n-  target\n+changed", 1);
    assert!(result.contains("! 5 |     target"), "{result}");
}

#[test]
fn already_there_requires_a_single_place_and_says_which_line() {
    let f = Fixture::new(&[("x.md", "return null;\nunique\nreturn null;\n")]);
    let repeated = patch(&f, "*** Update File: x.md\n-old\n+return null;", 1);
    assert!(!repeated.contains("already there"), "{repeated}");
    let unique = patch(&f, "*** Update File: x.md\n-old\n+unique", 1);
    assert!(unique.contains("already there at line 2"), "{unique}");
}
