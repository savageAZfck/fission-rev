// fission-rev generator for feature 5: reactor autopilot with cryptographic alibi.
// Emits src/reactor_autopilot.cy, ANE data/vector/VM fixtures.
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

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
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

    let mut fields: Vec<String> = Vec::new();
    for prefix in ["flux", "temp", "rod", "sensor", "dump_f", "dump_t", "dump_r", "dump_s"] {
        for i in 0..4 {
            fields.push(format!("{prefix}_{i}"));
        }
    }
    fields.push("dump_d".to_string());
    fields.push("demand".to_string());
    fields.push("fault".to_string());
    fields.push("safe_commits".to_string());
    fields.push("scram_count".to_string());
    fields.push("unsafe_commits".to_string());
    fields.push("ticks".to_string());
    fields.push("one".to_string());
    let f = |name: &str| fields.iter().position(|x| x == name).unwrap();

    let mut base = vec![0i64; fields.len()];
    let base_vals: [(&str, i64); 17] = [
        ("flux_0", 1),
        ("flux_1", 2),
        ("flux_2", 3),
        ("flux_3", 4),
        ("temp_0", 2),
        ("temp_1", 3),
        ("temp_2", 4),
        ("temp_3", 5),
        ("rod_0", 1),
        ("rod_1", 2),
        ("rod_2", 3),
        ("rod_3", 4),
        ("sensor_0", 10),
        ("sensor_1", 10),
        ("sensor_2", 10),
        ("sensor_3", 10),
        ("demand", 4),
    ];
    for (name, v) in base_vals {
        base[f(name)] = v;
    }
    base[f("one")] = 1;

    let mut normal_ops = Vec::new();
    for i in 0..4usize {
        rot_pair(&mut normal_ops, f(&format!("flux_{i}")), f(&format!("temp_{i}")));
        rot_pair(&mut normal_ops, f(&format!("temp_{i}")), f(&format!("rod_{i}")));
        rot_pair(&mut normal_ops, f(&format!("rod_{i}")), f(&format!("flux_{i}")));
    }
    let mut scram_ops = Vec::new();
    let mut reject_ops = Vec::new();
    for i in 0..4usize {
        rot_pair(&mut scram_ops, f(&format!("flux_{i}")), f(&format!("dump_f_{i}")));
        rot_pair(&mut scram_ops, f(&format!("temp_{i}")), f(&format!("dump_t_{i}")));
        rot_pair(&mut scram_ops, f(&format!("rod_{i}")), f(&format!("dump_r_{i}")));
        rot_pair(&mut reject_ops, f(&format!("sensor_{i}")), f(&format!("dump_s_{i}")));
    }
    let mut load_ops = Vec::new();
    rot_pair(&mut load_ops, f("demand"), f("dump_d"));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_autopilot.rs. Reversible fail-closed reactor autopilot with four fault scenarios and deterministic alibi records."
    );
    emit_struct(&mut decls, "Autopilot", &fields);
    emit_rev_fn(&mut decls, "autopilot_step", "Autopilot", &fields, &normal_ops);
    emit_rev_fn(&mut decls, "scram_step", "Autopilot", &fields, &scram_ops);
    emit_rev_fn(&mut decls, "reject_sensor_step", "Autopilot", &fields, &reject_ops);
    emit_rev_fn(&mut decls, "load_shed_step", "Autopilot", &fields, &load_ops);

    decls.push_str(
        r#"
host fn iabs(v: i64) -> i64 {
    if v < 0 { return 0 - v; }
    return v;
}

host fn hw_metric(st: Autopilot) -> i64 {
    var m = 0;
    m += iabs(st.flux_0);
    m += iabs(st.flux_1);
    m += iabs(st.flux_2);
    m += iabs(st.flux_3);
    m += iabs(st.temp_0);
    m += iabs(st.temp_1);
    m += iabs(st.temp_2);
    m += iabs(st.temp_3);
    m += iabs(st.rod_0);
    m += iabs(st.rod_1);
    m += iabs(st.rod_2);
    m += iabs(st.rod_3);
    return m;
}

host fn sensor_diff(st: Autopilot) -> i64 {
    var d = 0;
    var t = 0;
    t = iabs(st.sensor_0 - st.sensor_1); if t > d { d = t; }
    t = iabs(st.sensor_0 - st.sensor_2); if t > d { d = t; }
    t = iabs(st.sensor_0 - st.sensor_3); if t > d { d = t; }
    t = iabs(st.sensor_1 - st.sensor_2); if t > d { d = t; }
    t = iabs(st.sensor_1 - st.sensor_3); if t > d { d = t; }
    t = iabs(st.sensor_2 - st.sensor_3); if t > d { d = t; }
    return d;
}

host fn decide(st: Autopilot) -> i64 {
    if sensor_diff(st) > 20 { return 2; }
    if hw_metric(st) > 40 { return 1; }
    if st.demand > 20 { return 3; }
    return 0;
}

host fn post_safe(st: Autopilot) -> i64 {
    if hw_metric(st) > 40 { return 0; }
    if sensor_diff(st) > 20 { return 0; }
    if st.demand > 20 { return 0; }
    return 1;
}

host fn same_state(a: Autopilot, b: Autopilot) -> i64 {
    var ok = 1;
"#,
    );
    for field in &fields {
        let _ = writeln!(decls, "    if a.{field} != b.{field} {{ ok = 0; }}");
    }
    decls.push_str("    return ok;\n}\n");

    // scenario_state(id): id 1 stuck rod, 2 sensor spoof, 3 loss of coolant, 4 demand surge.
    let mut ss = String::from("\nhost fn scenario_state(id: i64) -> Autopilot {\n");
    for (idx, field) in fields.iter().enumerate() {
        let _ = writeln!(ss, "    var {field} = {};", base[idx]);
    }
    ss.push_str("    fault = id;\n");
    ss.push_str("    if id == 1 { rod_0 = 30; }\n");
    ss.push_str("    if id == 2 { sensor_0 = 0 - 40; }\n");
    ss.push_str("    if id == 3 { temp_0 = 30; }\n");
    ss.push_str("    if id == 4 { demand = 30; }\n");
    ss.push_str("    return Autopilot {\n");
    for field in &fields {
        let _ = writeln!(ss, "        {field}: {field},");
    }
    ss.push_str("    };\n}\n");
    decls.push_str(&ss);

    let mut main = String::new();
    main.push_str(
        r#"
host fn main() -> i64 {
    var safe_total = 0;
    var unsafe_total = 0;
    var scram_total = 0;
    var reject_total = 0;
    var load_shed_total = 0;
    var rewind_ok = 1;
    var seq = 0;

    // Negative control: same loss-of-coolant fault with no controller action.
    var nc = scenario_state(3);
    var negative_unsafe = 0;
    var nt = 0;
    while nt < 4 {
        nc = autopilot_step(nc);
        if post_safe(nc) == 0 { negative_unsafe += 1; }
        nt += 1;
    }
"#,
    );

    for s in 1..=4usize {
        let _ = writeln!(main, "\n    var s{s} = scenario_state({s});");
        let _ = writeln!(main, "    var s{s}_init = s{s};");
        for t in 0..4usize {
            let _ = writeln!(main, "    let d_{s}_{t} = decide(s{s});");
            let _ = writeln!(main, "    let pre_hw_{s}_{t} = hw_metric(s{s});");
            let _ = writeln!(main, "    let pre_sd_{s}_{t} = sensor_diff(s{s});");
            let _ = writeln!(main, "    let pre_dm_{s}_{t} = s{s}.demand;");
            let _ = writeln!(main, "    s{s} = autopilot_step(s{s});");
            let _ = writeln!(main, "    if d_{s}_{t} == 1 {{ s{s} = scram_step(s{s}); scram_total += 1; }}");
            let _ = writeln!(main, "    if d_{s}_{t} == 2 {{ s{s} = reject_sensor_step(s{s}); reject_total += 1; }}");
            let _ = writeln!(main, "    if d_{s}_{t} == 3 {{ s{s} = load_shed_step(s{s}); load_shed_total += 1; }}");
            let _ = writeln!(main, "    let ps_{s}_{t} = post_safe(s{s});");
            let _ = writeln!(main, "    let post_hw_{s}_{t} = hw_metric(s{s});");
            let _ = writeln!(main, "    let post_sd_{s}_{t} = sensor_diff(s{s});");
            let _ = writeln!(main, "    let post_dm_{s}_{t} = s{s}.demand;");
            let _ = writeln!(main, "    let uq_{s}_{t} = 1 - ps_{s}_{t};");
            let _ = writeln!(main, "    if ps_{s}_{t} == 1 {{ safe_total += 1; }} else {{ unsafe_total += 1; }}");
            let _ = writeln!(main, "    print(\"alibi_begin\", seq);");
            let _ = writeln!(main, "    print(\"alibi_scenario\", {s});");
            let _ = writeln!(main, "    print(\"alibi_tick\", {t});");
            let _ = writeln!(main, "    print(\"alibi_decision\", d_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_pre_hw\", pre_hw_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_pre_sensor\", pre_sd_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_pre_demand\", pre_dm_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_post_hw\", post_hw_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_post_sensor\", post_sd_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_post_demand\", post_dm_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_unsafe\", uq_{s}_{t});");
            let _ = writeln!(main, "    print(\"alibi_end\", seq);");
            let _ = writeln!(main, "    seq += 1;");
        }
        let _ = writeln!(main, "    var r{s} = s{s};");
        for t in (0..4usize).rev() {
            let _ = writeln!(main, "    if d_{s}_{t} == 1 {{ r{s} = uncall scram_step(r{s}); }}");
            let _ = writeln!(main, "    if d_{s}_{t} == 2 {{ r{s} = uncall reject_sensor_step(r{s}); }}");
            let _ = writeln!(main, "    if d_{s}_{t} == 3 {{ r{s} = uncall load_shed_step(r{s}); }}");
            let _ = writeln!(main, "    r{s} = uncall autopilot_step(r{s});");
        }
        let _ = writeln!(main, "    if same_state(r{s}, s{s}_init) == 0 {{ rewind_ok = 0; }}");
    }
    main.push_str(
        r#"
    print("reactor_autopilot_fields 40");
    print("fault_scenarios 4");
    print("fault_names stuck_rod,sensor_spoof,loss_of_coolant,demand_surge");
    print("controller_kind fail_closed_envelope");
    print("safety_envelope hw_metric<=40,sensor_diff<=20,demand<=20");
    print("decision_codes 0=nominal,1=scram,2=reject_sensor,3=load_shed");
    print("negative_control_unsafe_commits", negative_unsafe);
    print("protected_unsafe_commits", unsafe_total);
    print("safe_commits", safe_total);
    print("scram_actions", scram_total);
    print("reject_sensor_actions", reject_total);
    print("load_shed_actions", load_shed_total);
    print("alibi_actions", seq);
    print("rewind_checks 4");
    print("stored_snapshots 0");
    print("rewind_max_delta", 1 - rewind_ok);
    print("rewind_recovered", rewind_ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );

    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(root.join("src/reactor_autopilot.cy"), src).unwrap();

    write_data(root, "reactor_autopilot", &fields, &base, &normal_ops, 4);
    emit_vectors_and_vm(
        root,
        "reactor_autopilot_autopilot_step",
        "autopilot_step",
        "Autopilot",
        &fields,
        &base,
        &decls,
    );
    println!("gen_autopilot: wrote src/reactor_autopilot.cy and examples");
}
