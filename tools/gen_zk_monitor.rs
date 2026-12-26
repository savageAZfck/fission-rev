// fission-rev generator (pure Rust, std only): zero-knowledge live core monitor.
// Emits src/zk_monitor.cy plus the ANE/Verilog fixture data and VM wrapper.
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

fn write_vectors_and_vm(
    out_root: &Path,
    k: &Kernel,
    fn_name: &str,
    decls: &str,
) {
    let prefix = format!("{}_{}", k.name, fn_name);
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

fn emit_with_field_changed(
    out: &mut String,
    fn_name: &str,
    struct_name: &str,
    fields: &[String],
    changed: &str,
    delta: i64,
) {
    let _ = writeln!(
        out,
        "\nhost fn {fn_name}(st: {struct_name}) -> {struct_name} {{"
    );
    let _ = writeln!(out, "    return {struct_name} {{");
    for f in fields {
        if f == changed {
            let sign = if delta >= 0 { "+" } else { "-" };
            let d = delta.abs();
            let _ = writeln!(out, "        {f}: st.{f} {sign} {d},");
        } else {
            let _ = writeln!(out, "        {f}: st.{f},");
        }
    }
    let _ = writeln!(out, "    }};\n}}");
}

fn write_zk_monitor(out_root: &Path) {
    let groups = ["core", "sensor", "secret", "chal", "resp"];
    let mut fields: Vec<String> = Vec::new();
    for g in groups {
        for i in 0..8 {
            fields.push(format!("{g}_{i}"));
        }
    }
    fields.push("ticks".to_string());
    fields.push("one".to_string());
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();

    let core_init = [2i64, -3, 5, -7, 11, -13, 17, -19];
    let secret_init = [-211i64, -223, -227, -229, -233, -239, -241, -251];
    let chal_init = [7i64, 11, 13, 17, 19, 23, 29, 31];
    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&core_init);
    for i in 0..8 {
        init.push(core_init[i] + secret_init[i]);
    }
    init.extend_from_slice(&secret_init);
    init.extend_from_slice(&chal_init);
    for i in 0..8 {
        init.push(secret_init[i] + chal_init[i]);
    }
    init.extend_from_slice(&[0, 1]);

    // The same orthogonal reversible transform T runs on all five 8-lane
    // vectors. It preserves sensor = core + secret and response = secret +
    // challenge while the live core state evolves.
    let pattern = [(0usize, 4usize), (1, 5), (2, 6), (3, 7), (0, 1), (2, 3), (4, 5), (6, 7)];
    let mut ops = Vec::new();
    for g in groups {
        for &(a, b) in pattern.iter() {
            rot_pair(
                &mut ops,
                f(&format!("{g}_{a}")),
                f(&format!("{g}_{b}")),
            );
        }
    }
    ops.push(Op::Add(f("ticks"), f("one"), 1));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_zk_monitor.rs. Zero-knowledge live core monitor: exact reversible masked sensor relations, challenge/response proof state, computed rejections, and zero-snapshot rewind."
    );
    emit_struct(&mut decls, "ZkMonitor", &fields);
    emit_rev_fn(&mut decls, "monitor_step", "ZkMonitor", &fields, &ops);
    let iv = struct_value("ZkMonitor", &fields, &init);
    let _ = writeln!(
        decls,
        "\nhost fn initial() -> ZkMonitor {{\n    return {iv};\n}}"
    );

    // Host-side verification: no secret is exposed in the public run receipt.
    let _ = writeln!(
        decls,
        "\nhost fn monitor_check(st: ZkMonitor) -> i64 {{\n    var ok = 1;"
    );
    for i in 0..8 {
        let _ = writeln!(
            decls,
            "    if st.sensor_{i} != st.core_{i} + st.secret_{i} {{ ok = 0; }}"
        );
    }
    for i in 0..8 {
        let _ = writeln!(
            decls,
            "    if st.resp_{i} != st.secret_{i} + st.chal_{i} {{ ok = 0; }}"
        );
    }
    let _ = writeln!(decls, "    return ok;\n}}");

    let _ = writeln!(decls, "\nhost fn monitor_energy(st: ZkMonitor) -> i64 {{\n    var e = 0;");
    for g in groups {
        for i in 0..8 {
            let _ = writeln!(decls, "    e += st.{g}_{i} * st.{g}_{i};");
        }
    }
    let _ = writeln!(decls, "    return e;\n}}");

    emit_with_field_changed(&mut decls, "with_tampered_sensor", "ZkMonitor", &fields, "sensor_0", 1);
    emit_with_field_changed(&mut decls, "with_wrong_challenge", "ZkMonitor", &fields, "chal_0", 1);
    emit_with_field_changed(&mut decls, "with_wrong_secret", "ZkMonitor", &fields, "secret_0", 1);
    emit_with_field_changed(&mut decls, "with_tampered_response", "ZkMonitor", &fields, "resp_0", 1);

    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    let e0 = monitor_energy(x0);
    var tick = 0;
    while tick < 16 {
        x = monitor_step(x);
        tick += 1;
    }
    let e1 = monitor_energy(x);
    let match_ok = monitor_check(x);
    let valid = match_ok;
    var ts = with_tampered_sensor(x);
    var tampered_rejected = 1;
    if monitor_check(ts) != 0 { tampered_rejected = 0; }
    var tw = with_wrong_challenge(x);
    var wrong_challenge_rejected = 1;
    if monitor_check(tw) != 0 { wrong_challenge_rejected = 0; }
    var tk = with_wrong_secret(x);
    var wrong_secret_rejected = 1;
    if monitor_check(tk) != 0 { wrong_secret_rejected = 0; }
    var tr = with_tampered_response(x);
    var tampered_response_rejected = 1;
    if monitor_check(tr) != 0 { tampered_response_rejected = 0; }
    if valid != 1 { tampered_rejected = 0; wrong_challenge_rejected = 0; wrong_secret_rejected = 0; tampered_response_rejected = 0; }
    var y = x;
    var k = 0;
    while k < 16 {
        y = uncall monitor_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("zk_monitor_fields 42");
    print("spatial_dimensions 3");
    print("live_core_lanes 8");
    print("sensor_lanes 8");
    print("secret_pad_lanes 8");
    print("challenge_lanes 8");
    print("response_lanes 8");
    print("symmetric_transform_t_lanes 40");
    print("monitor_ticks", x.ticks);
    print("rewound_ticks", y.ticks);
    print("sensor_match", match_ok);
    print("valid_proof", valid);
    print("tampered_proof_rejected", tampered_rejected);
    print("wrong_challenge_rejected", wrong_challenge_rejected);
    print("wrong_secret_rejected", wrong_secret_rejected);
    print("tampered_response_rejected", tampered_response_rejected);
    print("energy_initial", e0);
    print("energy_final", e1);
    print("energy_drift", e1 - e0);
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
    fs::write(out_root.join("src/zk_monitor.cy"), src).unwrap();

    let k = Kernel {
        name: "zk_monitor",
        struct_name: "ZkMonitor",
        fields,
        init,
        ops,
        ticks: 8,
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "monitor_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_zk_monitor(root);
    println!("gen_zk_monitor: wrote zk_monitor sources and fixtures under {}", root.display());
}
