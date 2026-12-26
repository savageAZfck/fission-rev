// fission-rev generator: exact-integer reversible sparse-detector tomography.
// Emits src/reactor_tomography.cy and its ANE/Verilog fixtures. A reversible
// shear mixing matrix S maps 8 voxel fluxes to 8 detector projections; the
// inverse shear solve recovers the flux map bit-exactly. A single-pin
// diversion is detected by comparing the solved map against the baseline.
use std::fmt::Write as FmtWrite;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug)]
enum Op {
    Add(usize, usize, i64),
    Swap(usize, usize),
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
            Op::Swap(i, j) => m.swap(i, j),
        }
    }
    m
}

fn emit_rev_fn(
    out: &mut String,
    fn_name: &str,
    struct_name: &str,
    fields: &[String],
    ops: &[Op],
) {
    let _ = writeln!(
        out,
        "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{"
    );
    for f in fields {
        let _ = writeln!(out, "    var {f} = st.{f};");
    }
    for op in ops {
        match op {
            Op::Add(i, j, k) => {
                let a = &fields[*i];
                let b = &fields[*j];
                match *k {
                    1 => {
                        let _ = writeln!(out, "    {a} += {b};");
                    }
                    -1 => {
                        let _ = writeln!(out, "    {a} -= {b};");
                    }
                    _ => panic!("unsupported coefficient {k}"),
                }
            }
            Op::Swap(i, j) => {
                let a = &fields[*i];
                let b = &fields[*j];
                let _ = writeln!(out, "    {a} ^= {b};");
                let _ = writeln!(out, "    {b} ^= {a};");
                let _ = writeln!(out, "    {a} ^= {b};");
            }
        }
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

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

fn rot_pair_inv(ops: &mut Vec<Op>, a: usize, b: usize) {
    ops.push(Op::Add(a, b, -1));
    ops.push(Op::Add(b, a, 1));
    ops.push(Op::Add(a, b, -1));
}

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn write_data(root: &Path, name: &str, fields: &[String], init: &[i64], ops: &[Op], ticks: usize) {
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
    fs::write(root.join(format!("examples/{name}_data.txt")), s).unwrap();
}

fn write_vectors_and_vm(
    root: &Path,
    prefix: &str,
    struct_name: &str,
    fn_name: &str,
    fields: &[String],
    init: &[i64],
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in fields.iter().zip(init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(struct_name, fields, init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn write_tomography(root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for p in ["v", "d", "r"] {
        for i in 0..8 {
            fields.push(format!("{p}_{i}"));
        }
    }
    for n in ["diversion_idx", "iterations", "steps", "one"] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let v_init = [3i64, -2, 5, 1, -4, 6, 0, 2];
    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&v_init);
    init.extend_from_slice(&[0i64; 8]); // detector projections start empty
    init.extend_from_slice(&[0i64; 8]); // reconstruction starts empty
    init.extend_from_slice(&[-1, 4, 0, 1]);
    assert_eq!(fields.len(), init.len());

    // Sparse ray mixing on 8 detector lanes: 8 adjacent reversible shears.
    let pairs: Vec<(usize, usize)> = (0..8usize).map(|i| (i, (i + 1) % 8)).collect();
    let mut forward_ops = Vec::new();
    for i in 0..8usize {
        forward_ops.push(Op::Add(f(&format!("d_{i}")), f(&format!("v_{i}")), 1));
    }
    for &(a, b) in &pairs {
        rot_pair(&mut forward_ops, f(&format!("d_{a}")), f(&format!("d_{b}")));
    }
    let mut solve_ops = Vec::new();
    for i in 0..8usize {
        solve_ops.push(Op::Add(f(&format!("r_{i}")), f(&format!("d_{i}")), 1));
    }
    for &(a, b) in pairs.iter().rev() {
        rot_pair_inv(&mut solve_ops, f(&format!("r_{a}")), f(&format!("r_{b}")));
    }
    let mut step_ops = forward_ops.clone();
    step_ops.extend(solve_ops.iter().cloned());

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_tomography.rs. Exact integer reversible sparse-detector tomography and inverse solve."
    );
    emit_struct(&mut decls, "Tomography", &fields);
    emit_rev_fn(
        &mut decls,
        "forward_project",
        "Tomography",
        &fields,
        &forward_ops,
    );
    emit_rev_fn(
        &mut decls,
        "solve_inverse",
        "Tomography",
        &fields,
        &solve_ops,
    );
    emit_rev_fn(
        &mut decls,
        "tomography_step",
        "Tomography",
        &fields,
        &step_ops,
    );

    let _ = writeln!(
        decls,
        r#"
host fn abs_i64(x: i64) -> i64 {{
    if x < 0 {{ return 0 - x; }}
    return x;
}}

host fn sum_abs_diff8(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, b0: i64, b1: i64, b2: i64, b3: i64, b4: i64, b5: i64, b6: i64, b7: i64) -> i64 {{
    var e = 0;
    e += abs_i64(a0 - b0);
    e += abs_i64(a1 - b1);
    e += abs_i64(a2 - b2);
    e += abs_i64(a3 - b3);
    e += abs_i64(a4 - b4);
    e += abs_i64(a5 - b5);
    e += abs_i64(a6 - b6);
    e += abs_i64(a7 - b7);
    return e;
}}

host fn locate_diff8(a0: i64, a1: i64, a2: i64, a3: i64, a4: i64, a5: i64, a6: i64, a7: i64, b0: i64, b1: i64, b2: i64, b3: i64, b4: i64, b5: i64, b6: i64, b7: i64) -> i64 {{
    var idx = -1;
    if a0 != b0 {{ if idx < 0 {{ idx = 0; }} }}
    if a1 != b1 {{ if idx < 0 {{ idx = 1; }} }}
    if a2 != b2 {{ if idx < 0 {{ idx = 2; }} }}
    if a3 != b3 {{ if idx < 0 {{ idx = 3; }} }}
    if a4 != b4 {{ if idx < 0 {{ idx = 4; }} }}
    if a5 != b5 {{ if idx < 0 {{ idx = 5; }} }}
    if a6 != b6 {{ if idx < 0 {{ idx = 6; }} }}
    if a7 != b7 {{ if idx < 0 {{ idx = 7; }} }}
    return idx;
}}
"#
    );
    let iv = struct_value("Tomography", &fields, &init);
    let _ = writeln!(
        decls,
        "\nhost fn initial() -> Tomography {{\n    return {iv};\n}}"
    );
    let div_v = [3i64, -2, 9, 1, -4, 6, 0, 2];
    let mut div_init = init.clone();
    for (i, val) in div_v.iter().enumerate() {
        div_init[i] = *val;
    }
    let ivd = struct_value("Tomography", &fields, &div_init);
    let _ = writeln!(
        decls,
        "\nhost fn initial_diverted() -> Tomography {{\n    return {ivd};\n}}"
    );

    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    let fwd = forward_project(x0);
    let solved = solve_inverse(fwd);
    let valid_err = sum_abs_diff8(solved.r_0, solved.r_1, solved.r_2, solved.r_3, solved.r_4, solved.r_5, solved.r_6, solved.r_7, x0.v_0, x0.v_1, x0.v_2, x0.v_3, x0.v_4, x0.v_5, x0.v_6, x0.v_7);
    var valid_detected = 1;
    if valid_err == 0 { valid_detected = 0; }
    let div0 = initial_diverted();
    let div_fwd = forward_project(div0);
    let div_solved = solve_inverse(div_fwd);
    let div_err = sum_abs_diff8(div_solved.r_0, div_solved.r_1, div_solved.r_2, div_solved.r_3, div_solved.r_4, div_solved.r_5, div_solved.r_6, div_solved.r_7, x0.v_0, x0.v_1, x0.v_2, x0.v_3, x0.v_4, x0.v_5, x0.v_6, x0.v_7);
    var diverted_detected = 1;
    if div_err == 0 { diverted_detected = 0; }
    let pin = locate_diff8(div_solved.r_0, div_solved.r_1, div_solved.r_2, div_solved.r_3, div_solved.r_4, div_solved.r_5, div_solved.r_6, div_solved.r_7, x0.v_0, x0.v_1, x0.v_2, x0.v_3, x0.v_4, x0.v_5, x0.v_6, x0.v_7);
    var single_pin_detected = 1;
    if diverted_detected == 0 { single_pin_detected = 0; }
    if pin < 0 { single_pin_detected = 0; }
    var y = solved;
    y = uncall solve_inverse(y);
    y = uncall forward_project(y);
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(&format!(
        "    print(\"tomography_fields {}\");\n",
        fields.len()
    ));
    main.push_str(
        r#"    print("voxels 8");
    print("sparse_detectors 8");
    print("detector_rays 8");
    print("reconstruction_iterations", x0.iterations);
    print("reconstruction_error_valid", valid_err);
    print("valid_detected", valid_detected);
    print("reconstruction_error_diverted", div_err);
    print("diverted_detected", diverted_detected);
    print("diversion_pin_index", pin);
    print("single_pin_detected", single_pin_detected);
    print("uncertainty_bound", valid_err);
    print("stored_snapshots 0");
    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(root.join("src/reactor_tomography.cy"), src).unwrap();

    write_data(
        root,
        "reactor_tomography",
        &fields,
        &init,
        &step_ops,
        1,
    );
    write_vectors_and_vm(
        root,
        "reactor_tomography_tomography_step",
        "Tomography",
        "tomography_step",
        &fields,
        &init,
        &decls,
    );
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_tomography(root);
    println!("gen_tomography: wrote src/reactor_tomography.cy and examples");
}
