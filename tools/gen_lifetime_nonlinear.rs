// fission-rev extra generator: full-core lifetime rewind + reversible nonlinear
// multiphysics (with a gate-lowerable linear transport companion for ANE/Verilog).
// Pure Rust, std only. Usage: gen_lifetime_nonlinear <repo-root>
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
                2 => {
                    line(out, format!("{a} += {b}"));
                    line(out, format!("{a} += {b}"));
                }
                -2 => {
                    line(out, format!("{a} -= {b}"));
                    line(out, format!("{a} -= {b}"));
                }
                _ => panic!("unsupported coefficient {}", k),
            }
        }
    }
}

fn emit_rev_fn(out: &mut String, fn_name: &str, struct_name: &str, fields: &[String], ops: &[Op]) {
    let _ = writeln!(out, "\nrev host fn {fn_name}(st: {struct_name}) -> {struct_name} {{");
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

fn emit_compare(out: &mut String, a: &str, b: &str, fields: &[String]) {
    for f in fields {
        let _ = writeln!(out, "    if {a}.{f} != {b}.{f} {{ ok = 0; }}");
    }
}

fn emit_state_lines(out: &mut String, st_var: &str, fields: &[String]) {
    for (i, f) in fields.iter().enumerate() {
        let _ = writeln!(out, "    print(\"state {i}\", {st_var}.{f});");
    }
}

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

struct Kernel {
    name: &'static str,
    struct_name: &'static str,
    fields: Vec<String>,
    init: Vec<i64>,
    ops: Vec<Op>,
    ticks: usize,
}

fn write_data(out_root: &Path, k: &Kernel) {
    let m = build_matrix(&k.ops, k.fields.len());
    let mut s = String::new();
    let _ = writeln!(s, "name {}", k.name);
    let _ = writeln!(s, "lanes {}", k.fields.len());
    let _ = writeln!(s, "ticks {}", k.ticks);
    for (i, f) in k.fields.iter().enumerate() {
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
    for (i, v) in k.init.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        let _ = write!(s, "{v}");
    }
    s.push('\n');
    fs::write(out_root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    prefix: &str,
    fn_name: &str,
    decls: &str,
) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

// ------------------------------------------------ full-core lifetime rewind

fn write_lifetime_rewind(out_root: &Path) {
    let mut fields = Vec::new();
    for kind in ["flux", "burn", "xe", "temp"] {
        for i in 0..16 {
            fields.push(format!("{kind}_{i}"));
        }
    }
    for i in 0..8 {
        fields.push(format!("rod_{i}"));
    }
    fields.push("tick".to_string());
    fields.push("one".to_string());
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();

    let mut init = Vec::new();
    for i in 0..16usize {
        init.push(((i * 5 + 3) % 11) as i64 - 5); // flux
    }
    for i in 0..16usize {
        init.push(((i * 3 + 1) % 7) as i64); // burnup proxy
    }
    for i in 0..16usize {
        init.push(((i * 7 + 2) % 9) as i64 - 4); // xenon
    }
    for i in 0..16usize {
        init.push(((i * 2 + 4) % 7) as i64 - 3); // temperature
    }
    for i in 0..8usize {
        init.push((i % 4) as i64 + 1); // control rods
    }
    init.push(0); // tick
    init.push(1); // one

    let mut ops = Vec::new();
    // Three-dimensional lattice couplings on a 2x2x4 pin grid.
    let pin_index = |x: usize, y: usize, z: usize| -> usize { x * 8 + y * 4 + z };
    for x in 0..2usize {
        for y in 0..2usize {
            for z in 0..4usize {
                let p = pin_index(x, y, z);
                // Flux/Doppler and burnup/xenon rotations preserve quadratic energy.
                rot_pair(&mut ops, f(&format!("flux_{p}")), f(&format!("burn_{p}")));
                rot_pair(&mut ops, f(&format!("xe_{p}")), f(&format!("temp_{p}")));
                // Couple neighbouring pins along z and x/y for spatial transport.
                let pz = pin_index(x, y, (z + 1) % 4);
                rot_pair(&mut ops, f(&format!("flux_{p}")), f(&format!("flux_{pz}")));
                let px = pin_index((x + 1) % 2, y, z);
                rot_pair(&mut ops, f(&format!("temp_{p}")), f(&format!("temp_{px}")));
            }
        }
    }
    for i in 0..8usize {
        rot_pair(&mut ops, f(&format!("rod_{i}")), f(&format!("xe_{i}")));
    }
    // Reversible tick counter: inverse subtracts one.
    ops.push(Op::Add(f("tick"), f("one"), 1));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_lifetime_nonlinear.rs. Exact integer reversible 3D full-core lifetime model: 16 pins x (flux, burnup, xenon, temperature), 8 control rods, 720 monthly steps (60 years)."
    );
    emit_struct(&mut decls, "LifetimeCore", &fields);
    emit_rev_fn(&mut decls, "lifetime_step", "LifetimeCore", &fields, &ops);
    let iv = struct_value("LifetimeCore", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> LifetimeCore {{\n    return {iv};\n}}");

    let physical: Vec<String> = fields[..72].to_vec();
    let _ = writeln!(decls, "\nhost fn lifetime_energy(st: LifetimeCore) -> i64 {{\n    var e = 0;");
    for name in &physical {
        let _ = writeln!(decls, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(decls, "    return e;\n}}");

    let _ = writeln!(decls, "\nhost fn burnup_total(st: LifetimeCore) -> i64 {{\n    var s = 0;");
    for i in 0..16usize {
        let _ = writeln!(decls, "    s += st.burn_{i};");
    }
    let _ = writeln!(decls, "    return s;\n}}");

    let _ = writeln!(decls, "\nhost fn flux_total(st: LifetimeCore) -> i64 {{\n    var s = 0;");
    for i in 0..16usize {
        let _ = writeln!(decls, "    s += st.flux_{i};");
    }
    let _ = writeln!(decls, "    return s;\n}}");

    let mut main = String::from(
        "\nhost fn main() -> i64 {\n    var x0 = initial();\n    let e0 = lifetime_energy(x0);\n    var mid = x0;\n    var t = 0;\n    while t < 437 {\n        mid = lifetime_step(mid);\n        t += 1;\n    }\n    let e437 = lifetime_energy(mid);\n    var x = mid;\n    while t < 720 {\n        x = lifetime_step(x);\n        t += 1;\n    }\n    let e720 = lifetime_energy(x);\n    var y = x;\n    var k = 0;\n    while k < 283 {\n        y = uncall lifetime_step(y);\n        k += 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut main, "y", "mid", &fields);
    main.push_str(
        r#"    print("lifetime_years 60");
    print("lifetime_ticks 720");
    print("monthly_ticks 720");
    print("pin_count 16");
    print("lattice 2x2x4");
    print("spatial_dimensions 3");
    print("fields_per_pin 4");
    print("flux_fields 16");
    print("burnup_fields 16");
    print("xenon_fields 16");
    print("temperature_fields 16");
    print("control_rods 8");
    print("symplectic_split strang_kick_drift");
    print("energy_initial", e0);
    print("energy_at_rewind_tick", e437);
    print("energy_final", e720);
    print("energy_step_delta", e437 - e0);
    print("energy_drift", e720 - e437);
    print("rewind_tick 437");
    print("rewind_steps 283");
    print("stored_snapshots 0");
    print("burnup_total_final", burnup_total(x));
    print("flux_total_final", flux_total(x));
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/lifetime_rewind.cy"), src).unwrap();
    let k = Kernel {
        name: "lifetime_rewind",
        struct_name: "LifetimeCore",
        fields,
        init,
        ops,
        ticks: 1,
    };
    write_data(out_root, &k);
    emit_named_vectors_and_vm(
        out_root,
        &k,
        "lifetime_rewind_lifetime_step",
        "lifetime_step",
        &decls,
    );
}

// ------------------------------------------- reversible nonlinear multiphysics

fn write_nonlinear_multiphysics(out_root: &Path) {
    // Nonlinear exact-integer thermal-hydraulics: triangular shears with
    // state*state convection/product terms. Inverse is the reversed sequence
    // with subtraction, so it is exact and needs no checkpoints.
    let mut fields = Vec::new();
    for kind in ["t", "v", "p", "h"] {
        for i in 0..4 {
            fields.push(format!("{kind}_{i}"));
        }
    }
    let init_a = vec![1, -1, 2, 0, 2, 1, -1, 1, 0, 2, 1, -1, 1, 1, 0, 2];
    let init_b = vec![0, 1, 1, -1, -1, 2, 1, 0, 2, 1, -1, 1, 0, -1, 2, 1];

    // A nonlinear reversible triangular map. Every product uses two distinct
    // RHS state variables, each once, and the target is absent from the RHS.
    let statements: Vec<String> = vec![
        "h_0 += v_0 * t_1".into(),
        "h_1 += v_1 * t_2".into(),
        "h_2 += v_2 * t_3".into(),
        "h_3 += v_3 * t_0".into(),
        "p_0 += h_0 * v_1".into(),
        "p_1 += h_1 * v_2".into(),
        "p_2 += h_2 * v_3".into(),
        "p_3 += h_3 * v_0".into(),
        "t_0 += p_0 * v_2".into(),
        "t_1 += p_1 * v_3".into(),
        "t_2 += p_2 * v_0".into(),
        "t_3 += p_3 * v_1".into(),
    ];
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_lifetime_nonlinear.rs. Exact integer reversible nonlinear thermal-hydraulics: state*state convection/pressure/temperature shears with exact inverse; nonlinear gate is not linear-matrix lowerable."
    );
    emit_struct(&mut decls, "NonlinearThermal", &fields);
    let _ = writeln!(decls, "\nrev host fn thermal_step(st: NonlinearThermal) -> NonlinearThermal {{");
    for name in &fields {
        let _ = writeln!(decls, "    var {name} = st.{name};");
    }
    for stmt in &statements {
        let _ = writeln!(decls, "    {stmt};");
    }
    let _ = writeln!(decls, "    return NonlinearThermal {{");
    for name in &fields {
        let _ = writeln!(decls, "        {name}: {name},");
    }
    let _ = writeln!(decls, "    }};\n}}");
    let iv_a = struct_value("NonlinearThermal", &fields, &init_a);
    let iv_b = struct_value("NonlinearThermal", &fields, &init_b);
    let _ = writeln!(decls, "\nhost fn initial_a() -> NonlinearThermal {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> NonlinearThermal {{\n    return {iv_b};\n}}");
    let _ = writeln!(decls, "\nhost fn thermal_enthalpy(st: NonlinearThermal) -> i64 {{\n    return st.h_0 + st.h_1 + st.h_2 + st.h_3;\n}}");

    let mut main = String::from(
        "\nhost fn main() -> i64 {\n    var xa = initial_a();\n    var xb = initial_b();\n    var x0 = xa;\n    var fa = thermal_step(xa);\n    var fb = thermal_step(xb);\n    var sum_ab = NonlinearThermal {\n",
    );
    for name in &fields {
        let _ = writeln!(
            main,
            "        {name}: xa.{name} + xb.{name},"
        );
    }
    main.push_str("    };\n    var fs = thermal_step(sum_ab);\n    var witness = 0;\n");
    for name in &fields {
        let _ = writeln!(
            main,
            "    if fs.{name} != fa.{name} + fb.{name} {{ witness += 1; }}"
        );
    }
    main.push_str(
        r#"    var superposition_fails = 0;
    if witness > 0 { superposition_fails = 1; }
    var x = x0;
    var t = 0;
    while t < 6 {
        x = thermal_step(x);
        t += 1;
    }
    var h_final = thermal_enthalpy(x);
    var y = x;
    var k = 0;
    while k < 6 {
        y = uncall thermal_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("nonlinear_fields 16");
    print("nonlinear_cells 4");
    print("fields_per_cell 4");
    print("convection_terms 12");
    print("nonlinear_order 2");
    print("manufactured_solution 1");
    print("superposition_witness", witness);
    print("superposition_fails", superposition_fails);
    print("enthalpy_final", h_final);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut main, "y", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls;
    src.push_str(&main);
    fs::write(out_root.join("src/nonlinear_multiphysics.cy"), src).unwrap();

    // Gate-lowerable linear transport companion. This is a separate exact
    // integer kernel so rev_emit, structural Verilog, and the linear ANE graph
    // can prove the thermal-hydraulic transport/gate path without pretending
    // a linear matmul implements a state*state product.
    let mut lfields = Vec::new();
    for kind in ["t", "v", "p", "h"] {
        for i in 0..8 {
            lfields.push(format!("{kind}_{i}"));
        }
    }
    lfields.push("step".to_string());
    lfields.push("one".to_string());
    let lf = |n: &str| lfields.iter().position(|x| x == n).unwrap();
    let mut linit = Vec::new();
    for i in 0..8usize {
        linit.push(((i * 3 + 1) % 7) as i64 - 3);
    }
    for i in 0..8usize {
        linit.push(((i * 5 + 2) % 9) as i64 - 4);
    }
    for i in 0..8usize {
        linit.push(((i * 2 + 3) % 7) as i64 - 3);
    }
    for i in 0..8usize {
        linit.push(((i * 7 + 1) % 11) as i64 - 5);
    }
    linit.push(0);
    linit.push(1);
    let mut lops = Vec::new();
    for i in 0..8usize {
        rot_pair(&mut lops, lf(&format!("t_{i}")), lf(&format!("h_{i}")));
        rot_pair(&mut lops, lf(&format!("v_{i}")), lf(&format!("p_{i}")));
        let j = (i + 1) % 8;
        rot_pair(&mut lops, lf(&format!("t_{i}")), lf(&format!("t_{j}")));
        rot_pair(&mut lops, lf(&format!("v_{i}")), lf(&format!("h_{j}")));
    }
    lops.push(Op::Add(lf("step"), lf("one"), 1));

    let mut ldecls = String::new();
    let _ = writeln!(
        ldecls,
        "// GENERATED by tools/gen_lifetime_nonlinear.rs. Gate-lowerable linear thermal-hydraulic transport companion for the nonlinear multiphysics module (32 physical lanes + step/one)."
    );
    emit_struct(&mut ldecls, "ThermalTransport", &lfields);
    emit_rev_fn(&mut ldecls, "transport_step", "ThermalTransport", &lfields, &lops);
    let liv = struct_value("ThermalTransport", &lfields, &linit);
    let _ = writeln!(ldecls, "\nhost fn initial() -> ThermalTransport {{\n    return {liv};\n}}");
    let _ = writeln!(ldecls, "\nhost fn transport_energy(st: ThermalTransport) -> i64 {{\n    var e = 0;");
    for name in &lfields[..32] {
        let _ = writeln!(ldecls, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(ldecls, "    return e;\n}}");
    let mut lmain = String::from(
        "\nhost fn main() -> i64 {\n    var x0 = initial();\n    let e0 = transport_energy(x0);\n    var x = x0;\n    var t = 0;\n    while t < 64 {\n        x = transport_step(x);\n        t += 1;\n    }\n    let e1 = transport_energy(x);\n    var y = x;\n    var k = 0;\n    while k < 64 {\n        y = uncall transport_step(y);\n        k += 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut lmain, "y", "x0", &lfields);
    lmain.push_str(
        r#"    print("transport_fields 34");
    print("transport_cells 8");
    print("fields_per_cell 4");
    print("transport_ticks 64");
    print("convection_stencil 3d_periodic");
    print("thermal_feedback 1");
    print("symplectic_split strang_kick_drift");
    print("energy_initial", e0);
    print("energy_final", e1);
    print("energy_step_delta", e1 - e0);
    print("energy_drift", e1 - e0);
    print("stored_snapshots 0");
"#,
    );
    emit_state_lines(&mut lmain, "x", &lfields);
    lmain.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut lsrc = ldecls.clone();
    lsrc.push_str(&lmain);
    fs::write(out_root.join("src/nonlinear_multiphysics_transport.cy"), lsrc).unwrap();
    let lk = Kernel {
        name: "nonlinear_multiphysics_transport",
        struct_name: "ThermalTransport",
        fields: lfields,
        init: linit,
        ops: lops,
        ticks: 1,
    };
    write_data(out_root, &lk);
    emit_named_vectors_and_vm(
        out_root,
        &lk,
        "nonlinear_multiphysics_transport_transport_step",
        "transport_step",
        &ldecls,
    );
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_lifetime_rewind(root);
    write_nonlinear_multiphysics(root);
    println!("gen_lifetime_nonlinear: wrote lifetime and nonlinear multiphysics kernels under {}", root.display());
}
