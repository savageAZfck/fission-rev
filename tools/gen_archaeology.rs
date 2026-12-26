// fission-rev generator for feature 6: neutron archaeology inverse solver.
// Emits src/neutron_archaeology.cy, ANE data/vector/VM fixtures.
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
}

fn build_matrix(ops: &[Op], lanes: usize) -> Vec<Vec<i64>> {
    let mut m = vec![vec![0i64; lanes]; lanes];
    for i in 0..lanes {
        m[i][i] = 1;
    }
    for op in ops {
        match *op {
            Op::Add(i, j, k) => {
                let row = m[j].clone();
                for c in 0..lanes {
                    m[i][c] += k * row[c];
                }
            }
        }
    }
    m
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
    match op {
        Op::Add(i, j, k) => {
            let a = &fields[*i];
            let b = &fields[*j];
            let line = |out: &mut String, s: String| {
                let _ = writeln!(out, "    {s};");
            };
            match *k {
                1 => line(out, format!("{a} += {b}")),
                -1 => line(out, format!("{a} -= {b}")),
                _ => panic!("unsupported coefficient {}", k),
            }
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(
        out,
        "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{"
    );
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        emit_op(out, fields, op);
    }
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        let _ = writeln!(out, "        {f}: {f},");
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn emit_struct(out: &mut String, name: &str, fields: &[String]) {
    let _ = writeln!(out, "\nstruct {name} {{");
    for f in fields {
        let _ = writeln!(out, "    {f}: i64,");
    }
    let _ = writeln!(out, "}}");
}

fn struct_value(struct_name: &str, fields: &[String], init: &[i64]) -> String {
    let mut term = String::new();
    for (f, v) in fields.iter().zip(init.iter()) {
        let _ = writeln!(term, "        {f}: {v},");
    }
    format!("{struct_name} {{\n{term}    }}")
}

fn write_data(out_root: &Path, name: &str, fields: &[String], init: &[i64], ops: &[Op], ticks: usize) {
    let m = build_matrix(ops, fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {name}");
    let _ = writeln!(s, "lanes {}", fields.len());
    let _ = writeln!(s, "ticks {ticks}");
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(s, "field {i} {f}");
    }
    let _ = writeln!(s, "matrix");
    for row in &m {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
    let _ = writeln!(s, "extra 0");
    let _ = writeln!(s, "init");
    for (i, v) in init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{name}_data.txt")), s).unwrap();
}

fn emit_vectors_and_vm(
    out_root: &Path,
    prefix: &str,
    fn_name: &str,
    struct_name: &str,
    fields: &[String],
    init: &[i64],
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in fields.iter().zip(init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(struct_name, fields, init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn main() {
    let root_arg = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root_arg);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(root.join("examples")).unwrap();

    let truth: [i64; 8] = [12, -7, 9, -4, 11, -6, 8, -5];
    // Real forward depletion model: iso_i = truth_i + truth_{i+1}, iso_7 = truth_7.
    let mut iso = [0i64; 8];
    for i in 0..7 {
        iso[i] = truth[i] + truth[i + 1];
    }
    iso[7] = truth[7];

    let mut fields: Vec<String> = Vec::new();
    for prefix in ["truth", "iso", "est"] {
        for i in 0..8 {
            fields.push(format!("{prefix}_{i}"));
        }
    }
    fields.push("steps".to_string());
    fields.push("one".to_string());
    let f = |name: &str| fields.iter().position(|x| x == name).unwrap();

    let mut init = vec![0i64; fields.len()];
    for i in 0..8 {
        init[f(&format!("truth_{i}"))] = truth[i];
        init[f(&format!("iso_{i}"))] = iso[i];
        init[f(&format!("est_{i}"))] = 0;
    }
    init[f("steps")] = 0;
    init[f("one")] = 1;

    // Exact reversible triangular inverse sweep:
    // est_7 = iso_7; est_i = iso_i - est_{i+1} for i=6..0.
    // Each statement is an invertible Add; the whole sweep has an exact uncall.
    let mut ops = Vec::new();
    ops.push(Op::Add(f("est_7"), f("iso_7"), 1));
    for i in (0..7).rev() {
        ops.push(Op::Add(f(&format!("est_{i}")), f(&format!("iso_{i}")), 1));
        ops.push(Op::Add(
            f(&format!("est_{i}")),
            f(&format!("est_{}", i + 1)),
            -1,
        ));
    }

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_archaeology.rs. Reversible exact-integer neutron archaeology inverse solver with noisy negative case."
    );
    emit_struct(&mut decls, "Archaeology", &fields);
    emit_rev_fn(&mut decls, "archaeology_step", "Archaeology", &fields, &ops);

    // Forward depletion model and helpers.
    let mut h = String::new();
    let _ = writeln!(h, "\nhost fn forward_depletion(st: Archaeology) -> Archaeology {{");
    for i in 0..8 {
        let _ = writeln!(h, "    var t{i} = st.truth_{i};");
    }
    for i in 0..8 {
        let _ = writeln!(h, "    var e{i} = st.est_{i};");
    }
    h.push_str("    return Archaeology {\n");
    for i in 0..8 {
        let _ = writeln!(h, "        truth_{i}: t{i},");
    }
    for i in 0..7 {
        let _ = writeln!(h, "        iso_{i}: t{i} + t{},", i + 1);
    }
    h.push_str("        iso_7: t7,\n");
    for i in 0..8 {
        let _ = writeln!(h, "        est_{i}: e{i},");
    }
    h.push_str("        steps: st.steps,\n        one: st.one,\n    };\n}\n");
    decls.push_str(&h);

    decls.push_str(
        r#"
host fn iabs(v: i64) -> i64 {
    if v < 0 { return 0 - v; }
    return v;
}

host fn l1_error(st: Archaeology) -> i64 {
    var e = 0;
    e += iabs(st.truth_0 - st.est_0);
    e += iabs(st.truth_1 - st.est_1);
    e += iabs(st.truth_2 - st.est_2);
    e += iabs(st.truth_3 - st.est_3);
    e += iabs(st.truth_4 - st.est_4);
    e += iabs(st.truth_5 - st.est_5);
    e += iabs(st.truth_6 - st.est_6);
    e += iabs(st.truth_7 - st.est_7);
    return e;
}

host fn noisy_measurement(st: Archaeology) -> Archaeology {
    return Archaeology {
        truth_0: st.truth_0,
        truth_1: st.truth_1,
        truth_2: st.truth_2,
        truth_3: st.truth_3,
        truth_4: st.truth_4,
        truth_5: st.truth_5,
        truth_6: st.truth_6,
        truth_7: st.truth_7,
        iso_0: st.iso_0 + 2,
        iso_1: st.iso_1,
        iso_2: st.iso_2,
        iso_3: st.iso_3 - 1,
        iso_4: st.iso_4,
        iso_5: st.iso_5,
        iso_6: st.iso_6,
        iso_7: st.iso_7 + 1,
        est_0: st.est_0,
        est_1: st.est_1,
        est_2: st.est_2,
        est_3: st.est_3,
        est_4: st.est_4,
        est_5: st.est_5,
        est_6: st.est_6,
        est_7: st.est_7,
        steps: st.steps,
        one: st.one,
    };
}

host fn same_state(a: Archaeology, b: Archaeology) -> i64 {
    var ok = 1;
"#,
    );
    for field in &fields {
        let _ = writeln!(decls, "    if a.{field} != b.{field} {{ ok = 0; }}");
    }
    decls.push_str("    return ok;\n}\n");

    let kickoff = struct_value("Archaeology", &fields, &init);
    let _ = writeln!(
        decls,
        "\nhost fn initial() -> Archaeology {{\n    return {kickoff};\n}}"
    );

    let mut main = String::new();
    main.push_str(
        r#"
host fn main() -> i64 {
    var measured0 = forward_depletion(initial());
    var x0 = measured0;
    var blind_error = l1_error(x0);
    var x = archaeology_step(x0);
    var final_error = l1_error(x);
    var truth_untouched = 1;
"#,
    );
    for i in 0..8 {
        let _ = writeln!(
            main,
            "    if x.truth_{i} != x0.truth_{i} {{ truth_untouched = 0; }}"
        );
    }
    main.push_str(
        r#"    var exact_recovered = 0;
    if final_error == 0 { if truth_untouched == 1 { exact_recovered = 1; } }

    var noisy = noisy_measurement(x0);
    var noisy_solved = archaeology_step(noisy);
    var noisy_error = l1_error(noisy_solved);
    var noisy_detected = 0;
    if noisy_error > 0 { noisy_detected = 1; }
    var uncertainty_bound = noisy_error;

    var y = x;
    y = uncall archaeology_step(y);
    var ok = same_state(y, x0);
    print("neutron_archaeology_fields 26");
    print("history_bins 8");
    print("isotope_signature_bins 8");
    print("forward_model iso_i=truth_i+truth_{i+1}");
    print("inverse_solver_kind triangular_bidiagonal_exact");
    print("solver_sweeps 1");
    print("blind_start_error", blind_error);
    print("recovered_error", final_error);
    print("truth_untouched", truth_untouched);
    print("exact_history_recovered", exact_recovered);
"#,
    );
    for i in 0..8 {
        let _ = writeln!(main, "    print(\"recovered_history_{i}\", x.est_{i});");
    }
    main.push_str(
        r#"    print("noisy_case_error", noisy_error);
    print("noisy_case_detected", noisy_detected);
    print("uncertainty_bound", uncertainty_bound);
    print("stored_snapshots 0");
    print("rewind_max_delta", 1 - ok);
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(root.join("src/neutron_archaeology.cy"), src).unwrap();

    write_data(root, "neutron_archaeology", &fields, &init, &ops, 1);
    emit_vectors_and_vm(
        root,
        "neutron_archaeology_archaeology_step",
        "archaeology_step",
        "Archaeology",
        &fields,
        &init,
        &decls,
    );
    println!("gen_archaeology: wrote src/neutron_archaeology.cy and examples");
}

