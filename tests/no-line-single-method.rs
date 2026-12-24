//! Tests for frames without a line number whose mapping entries all have line ranges.

use proguard::{ProguardCache, ProguardMapper, ProguardMapping, StackFrame};

/// Remaps `a.a` without a line, checks that the mapper and the cache agree,
/// and returns `(class, method, line)` for each frame.
fn remap(mapping: &str) -> Vec<(String, String, usize)> {
    let mapping = ProguardMapping::new(mapping.as_bytes());
    let mut buf = Vec::new();
    ProguardCache::write(&mapping, &mut buf).unwrap();
    let cache = ProguardCache::parse(&buf).unwrap();
    cache.test();

    let trace = "java.lang.RuntimeException: x\n    at a.a(Unknown Source)\n";
    assert_eq!(
        ProguardMapper::new(mapping)
            .remap_stacktrace(trace)
            .unwrap(),
        cache.remap_stacktrace(trace).unwrap(),
    );

    cache
        .remap_frame(&StackFrame::new("a", "a", 0))
        .map(|f| (f.class().into(), f.method().into(), f.line().unwrap_or(0)))
        .collect()
}

fn frame(class: &str, method: &str, line: usize) -> (String, String, usize) {
    (class.into(), method.into(), line)
}

#[test]
fn single_method_uses_line_of_first_range() {
    let mapping = "\
com.example.BadView -> a:
    4:6:void onDraw(android.graphics.Canvas):63:63 -> a
    7:12:void onDraw(android.graphics.Canvas):65:65 -> a
    13:21:void onDraw(android.graphics.Canvas):60:60 -> a
";
    assert_eq!(remap(mapping), [frame("com.example.BadView", "onDraw", 63)]);
}

#[test]
fn inlined_calls_resolve_to_enclosing_method() {
    let mapping = "\
com.example.Main -> a:
    1:1:void com.example.Util.helper():10:10 -> a
    1:1:void run():30 -> a
    2:2:void run():31:31 -> a
";
    assert_eq!(remap(mapping), [frame("com.example.Main", "run", 30)]);
}

#[test]
fn single_lambda_skips_synthesized_wrapper() {
    let mapping = "\
com.example.Main$$ExternalSyntheticLambda0 -> a:
# {\"id\":\"com.android.tools.r8.synthesized\"}
    1:3:void run():0:0 -> a
    4:9:void com.example.Main.lambda$start$0():42:42 -> a
    4:9:void run():0 -> a
";
    assert_eq!(
        remap(mapping),
        [frame("com.example.Main", "lambda$start$0", 42)]
    );
}

#[test]
fn only_synthesized_entries_are_kept() {
    let mapping = "\
com.example.Main$$ExternalSyntheticLambda0 -> a:
# {\"id\":\"com.android.tools.r8.synthesized\"}
    1:3:void run():0:0 -> a
";
    assert_eq!(
        remap(mapping),
        [frame(
            "com.example.Main$$ExternalSyntheticLambda0",
            "run",
            0
        )]
    );
}

#[test]
fn overloads_stay_ambiguous() {
    let mapping = "\
com.example.Main -> a:
    1:1:void set(int):10:10 -> a
    2:2:void set(android.view.View):20:20 -> a
";
    assert_eq!(remap(mapping), [frame("com.example.Main", "set", 0)]);
}

#[test]
fn merged_lambdas_keep_previous_behavior() {
    let mapping = "\
com.example.Main$$ExternalSyntheticLambda0 -> a:
# {\"id\":\"com.android.tools.r8.synthesized\"}
    1:3:void com.example.Main.lambda$one$0():42:42 -> a
    1:3:void run():0 -> a
    4:9:void com.example.Main.lambda$two$1():50:50 -> a
    4:9:void run():0 -> a
";
    assert_eq!(
        remap(mapping),
        [
            frame("com.example.Main", "lambda$one$0", 42),
            frame("com.example.Main$$ExternalSyntheticLambda0", "run", 0),
        ]
    );
}
