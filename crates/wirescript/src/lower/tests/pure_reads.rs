//! Container reads with no exec chain, and `any` vars held in a one-element
//! array. A pure read runs on a trigger that fires when the grid loads, on
//! the update after its container changes and on a change to its key.

use super::*;
use crate::ir::port_registry::WirePort;

fn count(r: &LowerResult, class: &str) -> usize {
    nodes_of(&r.module, class).len()
}

/// The source of each `out` binding's value, by node.
fn output_sources(r: &LowerResult) -> Vec<crate::ir::NodeId> {
    nodes_of(&r.module, gc::MICROCHIP_OUTPUT)
        .iter()
        .filter_map(|n| source_of(r, n.id, WirePort::RerInput))
        .collect()
}

#[test]
fn a_pure_index_read_runs_on_load_on_a_container_change_and_on_a_key_change() {
    let r = compile_ok("in i: int\nvar xs: int[] = [1, 2]\nout o: int = xs[i]");
    let gets = nodes_of(&r.module, gc::ARRAY_GET);
    assert_eq!(gets.len(), 1);
    assert_eq!(
        output_sources(&r),
        vec![gets[0].id],
        "the output reads the get's value"
    );
    let trigger = source_of(&r, gets[0].id, WirePort::Exec).expect("the get has a trigger");
    assert_eq!(class_of(&r, trigger), gc::UNION);
    assert_eq!(count(&r, gc::EVENT_LOADED), 1);
    assert_eq!(count(&r, gc::CONTAINER_CHANGE_DETECTOR), 1);
    assert_eq!(count(&r, gc::CHANGE_DETECTOR_EXEC), 1);
    for gate in [
        gc::EVENT_LOADED,
        gc::CONTAINER_CHANGE_DETECTOR,
        gc::CHANGE_DETECTOR_EXEC,
    ] {
        let from = nodes_of(&r.module, gate)[0].id;
        assert!(
            exec_reaches(&r.module, from, gets[0].id),
            "{gate} runs the read"
        );
    }
}

#[test]
fn pure_reads_share_their_triggers() {
    let r = compile_ok(
        "in i: int\nin k: string\nvar xs: int[] = [1, 2]\nvar m: Map<string, int>\n\
         out a: int = xs[i]\nout b: int = xs.get(i)\nout n: int = xs.length()\n\
         out c: int = m[k]\nout h: bool = m.has(k)",
    );
    assert_eq!(
        count(&r, gc::EVENT_LOADED),
        1,
        "one load event for every read"
    );
    assert_eq!(
        count(&r, gc::CONTAINER_CHANGE_DETECTOR),
        2,
        "one per container"
    );
    assert_eq!(
        count(&r, gc::CHANGE_DETECTOR_EXEC),
        2,
        "one per container and key"
    );
}

#[test]
fn a_constant_key_and_an_immutable_container_need_no_detector() {
    let r = compile_ok("var xs: int[] = [1, 2]\nout o: int = xs[0]");
    assert_eq!(count(&r, gc::CHANGE_DETECTOR_EXEC), 0);
    let r = compile_ok("in i: int\nout o: int = [5, 6, 7][i]");
    assert_eq!(
        count(&r, gc::CONTAINER_CHANGE_DETECTOR),
        0,
        "a literal never changes"
    );
    assert_eq!(count(&r, gc::CHANGE_DETECTOR_EXEC), 1);
}

#[test]
fn a_nested_pure_read_has_a_trigger_of_its_own() {
    let r = compile_ok(
        "in j: int\nvar xs: int[] = [1, 2]\nvar ys: int[] = [1, 0]\nout o: int = xs[ys[j]]",
    );
    assert_eq!(count(&r, gc::ARRAY_GET), 2);
    assert_eq!(
        count(&r, gc::CONTAINER_CHANGE_DETECTOR),
        2,
        "each array is watched"
    );
}

#[test]
fn a_record_column_read_follows_its_column() {
    let r =
        compile_ok("in i: int\ntype P = { x: int, y: int }\nvar pts: P[]\nout o: int = pts[i].x");
    let gets = nodes_of(&r.module, gc::ARRAY_GET);
    assert_eq!(gets.len(), 1, "only the `x` column is read");
    assert_eq!(count(&r, gc::CONTAINER_CHANGE_DETECTOR), 1);
}

#[test]
fn an_any_var_is_a_one_element_any_array() {
    let r = compile_ok("var held: any = 5");
    assert_eq!(count(&r, gc::VAR), 0);
    let arrays = nodes_of(&r.module, gc::ARRAY_VAR);
    assert_eq!(arrays.len(), 1);
    assert_eq!(
        arrays[0].properties.get(&crate::intern::sym::INITIAL_VALUE),
        Some(&Literal::Array(vec![Literal::Int(5)]))
    );
}

#[test]
fn an_any_var_is_read_and_written_at_index_zero() {
    let r = compile_ok(
        "in p: any\nin go: exec\nvar held: any\nvar out1: any\n\
         on go {\n  held = p\n  held += 1\n  out1 = held\n}\nout o: any = held",
    );
    assert_eq!(
        count(&r, gc::VAR_INCREMENT),
        0,
        "a cell has no increment gate"
    );
    assert_eq!(count(&r, gc::MATH_ADD), 1, "`+=` reads, adds and sets");
    assert_eq!(count(&r, gc::ARRAY_SET_AT_INDEX), 3);
    // The handler's reads chain on its exec; the `out` reads on a trigger.
    assert_eq!(count(&r, gc::EVENT_LOADED), 1);
    // The index is the literal 0, inlined into the gate or wired from one.
    for get in nodes_of(&r.module, gc::ARRAY_GET) {
        assert!(
            source_of(&r, get.id, WirePort::Index).is_none_or(|n| class_of(&r, n) == gc::LITERAL),
            "a cell is read at a constant index"
        );
    }
}

#[test]
fn an_any_var_has_no_ref() {
    assert!(has_error(
        &compile("var held: any = 0\nlet r = &held"),
        "WS008"
    ));
}
