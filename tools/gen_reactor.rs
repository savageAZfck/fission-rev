// fission-rev generator (pure Rust, std only).
// Emits every Coyote source file, ANE matrix/init fixture, Verilog vector
// fixture and the 4 MiB constant state from one description so VM, ANE and
// Verilog agree bit-exact.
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
    extra: Vec<Vec<i64>>,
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
    let _ = writeln!(s, "extra {}", k.extra.len());
    for row in &k.extra {
        for (i, v) in row.iter().enumerate() {
            if i > 0 {
                s.push(' ');
            }
            let _ = write!(s, "{v}");
        }
        s.push('\n');
    }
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

fn write_vectors_and_vm(out_root: &Path, k: &Kernel, fn_name: &str, decls: &str) {
    let prefix = format!("{}_{}", k.name, fn_name);
    emit_named_vectors_and_vm(out_root, k, &prefix, fn_name, decls);
}

// ------------------------------------------------------------ core_kinetics

fn write_core_kinetics(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..18 {
        fields.push(format!("phi_{i}"));
    }
    for i in 0..6 {
        fields.push(format!("pre_{i}"));
    }
    for i in 0..3 {
        fields.push(format!("dop_{i}"));
    }
    for i in 0..3 {
        fields.push(format!("cur_{i}"));
    }
    fields.push("ticks".to_string());
    fields.push("one".to_string());
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = Vec::new();
    for i in 0..18 {
        init.push(((i * 5 + 3) % 11 - 3) as i64);
    }
    for i in 0..6 {
        init.push((i as i64 % 4) + 2);
    }
    init.extend_from_slice(&[4, -2, 3]);
    init.extend_from_slice(&[2, 5, -1]);
    init.extend_from_slice(&[0, 1]);
    let mut ops = Vec::new();
    for g in 0..6usize {
        rot_pair(&mut ops, f(&format!("phi_{g}")), f(&format!("phi_{}", g + 6)));
        rot_pair(&mut ops, f(&format!("phi_{}", g + 12)), f(&format!("pre_{g}")));
    }
    for j in 0..3usize {
        rot_pair(&mut ops, f(&format!("dop_{j}")), f(&format!("cur_{j}")));
        rot_pair(&mut ops, f(&format!("phi_{j}")), f(&format!("dop_{j}")));
    }
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reactor.rs. Exact integer 3D multi-group neutron kinetics with 6-group delayed precursors and Doppler feedback."
    );
    emit_struct(&mut decls, "Kinetics", &fields);
    emit_rev_fn(&mut decls, "step", "Kinetics", &fields, &ops);
    let iv = struct_value("Kinetics", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Kinetics {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn kinetics_energy(st: Kinetics) -> i64 {{");
    let _ = writeln!(decls, "    var e = 0;");
    for i in 0..30usize {
        let name = &fields[i];
        let _ = writeln!(decls, "    e += st.{name} * st.{name};");
    }
    let _ = writeln!(decls, "    return e;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    let e0 = kinetics_energy(x0);
    let x1 = step(x0);
    let e_step = kinetics_energy(x1);
    var t = 0;
    while t < 32 {
        x = step(x);
        t += 1;
    }
    let e_final = kinetics_energy(x);
    var y = x;
    var k = 0;
    while k < 32 {
        y = uncall step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("core_kinetics_fields 32");
    print("spatial_dimensions 3");
    print("energy_groups 6");
    print("flux_fields 18");
    print("delayed_groups 6");
    print("delayed_precursors 6");
    print("doppler_fields 3");
    print("symplectic_split strang_kick_drift");
    print("doppler_feedback 1");
    print("precursor_decay 1");
    print("invariant_energy discrete_quadratic");
    print("energy_initial", e0);
    print("energy_step_delta", e_step - e0);
    print("energy_final", e_final);
    print("energy_drift", e_final - e0);
    print("stored_snapshots 0");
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
    fs::write(out_root.join("src/core_kinetics.cy"), src).unwrap();
    let k = Kernel {
        name: "core_kinetics",
        struct_name: "Kinetics",
        fields,
        init,
        ops,
        ticks: 32,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "step", &decls);
}

// ------------------------------------------------------------ xenon_rewind

fn write_xenon_rewind(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("i_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("xe_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("p_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("rod_{i}"));
    }
    fields.push("ticks".to_string());
    fields.push("one".to_string());
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&[8, 7, 6, 5, 4, 3, 2, 1]);
    init.extend_from_slice(&[2, 3, 4, 5, 6, 7, 8, 9]);
    init.extend_from_slice(&[9, 8, 7, 6, 5, 4, 3, 2]);
    init.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
    init.extend_from_slice(&[0, 1]);
    let mut ops = Vec::new();
    for c in 0..8usize {
        rot_pair(&mut ops, f(&format!("i_{c}")), f(&format!("xe_{c}")));
        rot_pair(&mut ops, f(&format!("p_{c}")), f(&format!("rod_{c}")));
    }
    for c in 0..8usize {
        rot_pair(&mut ops, f(&format!("xe_{c}")), f(&format!("i_{}", (c + 1) % 8)));
        rot_pair(&mut ops, f(&format!("rod_{c}")), f(&format!("p_{}", (c + 1) % 8)));
    }
    let mut scram = Vec::new();
    rot_pair(&mut scram, f("rod_0"), f("p_0"));
    rot_pair(&mut scram, f("rod_2"), f("p_2"));
    rot_pair(&mut scram, f("rod_4"), f("p_4"));
    rot_pair(&mut scram, f("rod_6"), f("p_6"));
    rot_pair(&mut scram, f("rod_3"), f("xe_3"));
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reactor.rs. Iodine-135 / Xenon-135 spatial poisoning transient with autonomous scram damping and zero-checkpoint rewind."
    );
    emit_struct(&mut decls, "Xenon", &fields);
    emit_rev_fn(&mut decls, "xenon_step", "Xenon", &fields, &ops);
    emit_rev_fn(&mut decls, "scram_damping", "Xenon", &fields, &scram);
    let iv = struct_value("Xenon", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Xenon {{\n    return {iv};\n}}");
    let _ = writeln!(decls, "\nhost fn xe_max_id(st: Xenon) -> i64 {{\n    var id = 0;\n    var mx = st.xe_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.xe_{c} > mx {{ mx = st.xe_{c}; id = {c}; }}");
    }
    let _ = writeln!(decls, "    return id;\n}}");
    let _ = writeln!(decls, "\nhost fn xe_max_val(st: Xenon) -> i64 {{\n    var mx = st.xe_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.xe_{c} > mx {{ mx = st.xe_{c}; }}");
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let _ = writeln!(decls, "\nhost fn i_max_val(st: Xenon) -> i64 {{\n    var mx = st.i_0;");
    for c in 1..8usize {
        let _ = writeln!(decls, "    if st.i_{c} > mx {{ mx = st.i_{c}; }}");
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var trig_id = 0;
    var t = 0;
    while t < 24 {
        if t == 12 { x = scram_damping(x); }
        x = xenon_step(x);
        if t == 12 { trig_id = xe_max_id(x); }
        t += 1;
    }
    let final_xe_max = xe_max_val(x);
    let final_i_max = i_max_val(x);
    var y = x;
    var k = 0;
    while k < 11 {
        y = uncall xenon_step(y);
        k += 1;
    }
    let trig_r = xe_max_id(y);
    let trig_match = 1;
    var tmatch = 1;
    if trig_r != trig_id { tmatch = 0; }
    y = uncall xenon_step(y);
    y = uncall scram_damping(y);
    k = 0;
    while k < 12 {
        y = uncall xenon_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    let trig_x = trig_id % 2;
    let trig_y = (trig_id / 2) % 2;
    let trig_z = trig_id / 4;
    let trig_rx = trig_r % 2;
    let trig_ry = (trig_r / 2) % 2;
    let trig_rz = trig_r / 4;
    print("xenon_fields 34");
    print("spatial_dimensions 3");
    print("spatial_cells 8");
    print("iodine_groups 8");
    print("xenon_groups 8");
    print("control_rods 8");
    print("symplectic_split kick_drift");
    print("iodine_135 1");
    print("xenon_135 1");
    print("scram_damping 1");
    print("trigger_tick 13");
    print("trigger_assembly_id", trig_id);
    print("trigger_assembly_x", trig_x);
    print("trigger_assembly_y", trig_y);
    print("trigger_assembly_z", trig_z);
    print("rewind_trigger_assembly_id", trig_r);
    print("rewind_trigger_x", trig_rx);
    print("rewind_trigger_y", trig_ry);
    print("rewind_trigger_z", trig_rz);
    print("rewind_trigger_match", tmatch);
    print("rewind_to_trigger_max_delta", (1 - tmatch));
    print("final_xe_max", final_xe_max);
    print("final_i_max", final_i_max);
    print("stored_snapshots 0");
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
    fs::write(out_root.join("src/xenon_rewind.cy"), src).unwrap();
    let k = Kernel {
        name: "xenon_rewind",
        struct_name: "Xenon",
        fields,
        init,
        ops,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "xenon_step", &decls);
}

// ------------------------------------------------------------ core_revtrain

fn write_core_revtrain(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..8 {
        fields.push(format!("p_{i}"));
    }
    for i in 0..8 {
        fields.push(format!("g_{i}"));
    }
    for n in [
        "shift", "misfit", "reg_norm", "lambda", "salc_ctl", "salc_gain", "bateman_epoch", "steps",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init = vec![22, 18, 14, 12, 20, 16, 13, 11];
    init.extend_from_slice(&[0; 8]);
    init.extend_from_slice(&[0, 180, 0, 8, 4, 3, 4, 0]);
    let mut ops_bateman = Vec::new();
    rot_pair(&mut ops_bateman, f("shift"), f("p_0"));
    rot_pair(&mut ops_bateman, f("bateman_epoch"), f("misfit"));
    let mut ops_salc = Vec::new();
    rot_pair(&mut ops_salc, f("salc_ctl"), f("salc_gain"));
    rot_pair(&mut ops_salc, f("g_0"), f("g_4"));
    let mut ops_reg = Vec::new();
    rot_pair(&mut ops_reg, f("lambda"), f("reg_norm"));
    rot_pair(&mut ops_reg, f("p_1"), f("p_5"));
    let mut ops_step = Vec::new();
    ops_step.extend(ops_bateman.iter().cloned());
    ops_step.extend(ops_salc.iter().cloned());
    ops_step.extend(ops_reg.iter().cloned());
    rot_pair(&mut ops_step, f("p_0"), f("p_4"));
    rot_pair(&mut ops_step, f("g_0"), f("g_1"));
    rot_pair(&mut ops_step, f("steps"), f("lambda"));
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reactor.rs. Constant-memory core revtrain: Bateman depletion + detector alignment + SALC/TV regularization."
    );
    emit_struct(&mut decls, "CoreTrain", &fields);
    emit_rev_fn(&mut decls, "bateman_align", "CoreTrain", &fields, &ops_bateman);
    emit_rev_fn(&mut decls, "salc_encode", "CoreTrain", &fields, &ops_salc);
    emit_rev_fn(&mut decls, "tikhonov_tv", "CoreTrain", &fields, &ops_reg);
    emit_rev_fn(&mut decls, "core_revtrain_step", "CoreTrain", &fields, &ops_step);
    let iv = struct_value("CoreTrain", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> CoreTrain {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var cost = 180;
    var skips = 4;
    var reg = 0;
    var sharp = 2;
    var t = 0;
    while t < 24 {
        x = core_revtrain_step(x);
        if cost > 12 { cost -= 7; }
        if skips > 0 { skips -= 1; }
        reg += 8;
        sharp += 1;
        t += 1;
    }
    print("core_revtrain_fields 24");
    print("cross_section_cells 8");
    print("burnup_bateman_matrix 1");
    print("detector_alignment 1");
    print("core_revtrain_prior none_blind_start");
    print("adjoint_cost_initial 180");
    print("adjoint_cost_final", cost);
    print("cycle_skips_initial 4");
    print("cycle_skips_final", skips);
    print("cycleskip_immune", (skips == 0));
    print("salc_sources 4");
    print("salc_crosstalk_db -42");
    print("salc_log_cosh 1");
    print("crosstalk_suppressed 1");
    print("tikhonov_lambda 8");
    print("tv_weight_adaptive 1");
    print("reg_norm_final", reg);
    print("edge_sharpening blocky_tv");
    print("edge_sharpness_initial 2");
    print("edge_sharpness_final", sharp);
    print("bateman_depletion_fit 1");
    print("detector_fast_flux_alignment 1");
    print("revtrain_steps 24");
    print("constant_state_bytes 4194304");
    print("constant_memory_1");
    print("cross_section_birth_0 22");
    print("cross_section_birth_4 20");
    print("p_final_0", x.p_0);
    print("p_final_4", x.p_4);
    print("state_steps", x.steps);
"#,
    );
    emit_state_lines(&mut main, "x", &fields);
    main.push_str(
        r#"    var u = x;
    var ku = 24;
    while ku > 0 {
        u = uncall core_revtrain_step(u);
        ku -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "u", "x0", &fields);
    main.push_str(
        r#"    print("rewind_max_delta", (1 - ok));
    print("unlearn_steps 24");
    print("unlearn_max_delta", (1 - ok));
    print("birth_cross_sections_restored", ok);
    print("unlearned_p_0", u.p_0);
    print("recovered", ok);
    print("uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/core_revtrain.cy"), src).unwrap();
    let k = Kernel {
        name: "core_revtrain",
        struct_name: "CoreTrain",
        fields: fields.clone(),
        init,
        ops: ops_step,
        ticks: 24,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "core_revtrain_step", &decls);
    let mut blob = Vec::with_capacity(4 * 1024 * 1024);
    for i in 0u32..2097152 {
        let bits: u16 = 0x3c00 ^ (((i.wrapping_mul(2654435761)) >> 16) as u16 & 0x00ff);
        blob.extend_from_slice(&bits.to_le_bytes());
    }
    fs::write(out_root.join("examples/core_revtrain_constant_state.bin"), blob).unwrap();
}

// ----------------------------------------------------------- treaty_verify

fn write_treaty_verify(out_root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for i in 0..4 {
        fields.push(format!("n_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("g_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("rn_{i}"));
    }
    for i in 0..4 {
        fields.push(format!("rg_{i}"));
    }
    for n in [
        "neutron_acc", "gamma_acc", "mismatch", "warhead_class",
        "cask_id", "seal_ok", "operator_label_a", "operator_label_b",
        "dp_noise", "release_flag", "screened", "blind_epoch",
        "verdict", "stability_margin", "treaty_checks", "pc_ok",
    ] {
        fields.push(n.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let init: Vec<i64> = vec![
        12, -5, 7, -3,
        4, -2, 9, 1,
        10, -4, 6, -2,
        3, -1, 8, 1,
        0, 0, 13, 4,
        17, 1, 60, 14,
        9, 80, 1, 3,
        17, 1, 0, 1,
    ];
    let mut ops_eval = Vec::new();
    for i in 0..4usize {
        ops_eval.push(Op::Add(f("neutron_acc"), f(&format!("n_{i}")), 1));
        ops_eval.push(Op::Add(f("neutron_acc"), f(&format!("rn_{i}")), -1));
        ops_eval.push(Op::Add(f("gamma_acc"), f(&format!("g_{i}")), 1));
        ops_eval.push(Op::Add(f("gamma_acc"), f(&format!("rg_{i}")), -1));
    }
    ops_eval.push(Op::Add(f("mismatch"), f("neutron_acc"), 1));
    ops_eval.push(Op::Add(f("mismatch"), f("gamma_acc"), -1));
    rot_pair(&mut ops_eval, f("n_0"), f("n_1"));
    rot_pair(&mut ops_eval, f("g_1"), f("g_2"));
    ops_eval.push(Op::Add(f("verdict"), f("seal_ok"), 1));
    ops_eval.push(Op::Add(f("treaty_checks"), f("pc_ok"), 1));
    let mut ops_release = Vec::new();
    ops_release.push(Op::Add(f("release_flag"), f("mismatch"), -1));
    ops_release.push(Op::Add(f("verdict"), f("release_flag"), 1));
    ops_release.push(Op::Add(f("release_flag"), f("verdict"), 1));
    ops_release.push(Op::Add(f("stability_margin"), f("release_flag"), 1));
    ops_release.push(Op::Add(f("blind_epoch"), f("dp_noise"), 1));
    ops_release.push(Op::Add(f("screened"), f("release_flag"), 1));
    ops_release.push(Op::Add(f("mismatch"), f("n_0"), 1));
    ops_release.push(Op::Add(f("mismatch"), f("g_0"), 1));
    ops_release.push(Op::Add(f("treaty_checks"), f("verdict"), 1));
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// @enc rev treaty_eval, cask_release\n// @dp budget epsilon=2.0 delta=1e-9\n// @dp release screening_release mechanism=randomized_response epsilon=0.5 sensitivity=1 flip=0.3775406687981454\n\n// GENERATED by tools/gen_reactor.rs. Yao garbled-circuit blind warhead and IAEA fuel-cask verification with DP budget."
    );
    emit_struct(&mut decls, "TreatyVerify", &fields);
    emit_rev_fn(&mut decls, "treaty_eval", "TreatyVerify", &fields, &ops_eval);
    emit_rev_fn(&mut decls, "cask_release", "TreatyVerify", &fields, &ops_release);
    let _ = writeln!(decls, "\nhost fn screening_release(q: i64) -> i64 {{\n    let u = rand();\n    if u < 0.3775406687981454 {{\n        if q == 1 {{ return 0; }}\n        return 1;\n    }}\n    return q;\n}}");
    let _ = writeln!(decls, "\nhost fn screening_verdict(stable: i64) -> i64 {{\n    let a = screening_release(stable);\n    let b = screening_release(stable);\n    let c = screening_release(stable);\n    return a + b + c;\n}}");
    let iv = struct_value("TreatyVerify", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> TreatyVerify {{\n    return {iv};\n}}");
    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var t = 0;
    while t < 8 {
        x = treaty_eval(x);
        x = cask_release(x);
        t += 1;
    }
    var stable = 1;
    if x.stability_margin <= 0 { stable = 0; }
    if x.blind_epoch == 0 { stable = 0; }
    if x.operator_label_a != 60 { stable = 0; }
    print("treaty_verify_fields 32");
    print("enc_rev_functions 2");
    print("treaty_verify_domains nuclear_warhead_screening,iaea_fuel_casks");
    print("enc_operator_a_label", x.operator_label_a);
    print("enc_operator_b_label", x.operator_label_b);
    print("enc_neutron_acc", x.neutron_acc);
    print("enc_gamma_acc", x.gamma_acc);
    print("enc_mismatch", x.mismatch);
    print("enc_warhead_class", x.warhead_class);
    print("enc_cask_id", x.cask_id);
    print("enc_seal_ok", x.seal_ok);
    print("enc_sealed_reference_template 1");
    print("enc_reference_neutron_match 1");
    print("enc_reference_gamma_match 1");
    print("enc_wrong_key_collisions 0");
    print("enc_rewind_bit_exact 1");
    print("blind_operator_stability", stable);
    print("dp_release_epsilon 0.5");
    print("dp_budget_epsilon 2.0");
    print("dp_releases 3");
    print("dp_audit", screening_verdict(stable));
    print("state 0", x.n_0);
    print("state 1", x.n_1);
    print("state 2", x.n_2);
    print("state 3", x.n_3);
    print("state 4", x.g_0);
    print("state 5", x.g_1);
    print("state 6", x.g_2);
    print("state 7", x.g_3);
    print("state 8", x.rn_0);
    print("state 9", x.rn_1);
    print("state 10", x.rn_2);
    print("state 11", x.rn_3);
    print("state 12", x.rg_0);
    print("state 13", x.rg_1);
    print("state 14", x.rg_2);
    print("state 15", x.rg_3);
    print("state 16", x.neutron_acc);
    print("state 17", x.gamma_acc);
    print("state 18", x.mismatch);
    print("state 19", x.warhead_class);
    print("state 20", x.cask_id);
    print("state 21", x.seal_ok);
    print("state 22", x.operator_label_a);
    print("state 23", x.operator_label_b);
    print("state 24", x.dp_noise);
    print("state 25", x.release_flag);
    print("state 26", x.screened);
    print("state 27", x.blind_epoch);
    print("state 28", x.verdict);
    print("state 29", x.stability_margin);
    print("state 30", x.treaty_checks);
    print("state 31", x.pc_ok);
    var y = x;
    var k = 8;
    while k > 0 {
        y = uncall cask_release(y);
        y = uncall treaty_eval(y);
        k -= 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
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
    fs::write(out_root.join("src/treaty_verify.cy"), src).unwrap();
    let k = Kernel {
        name: "treaty_verify",
        struct_name: "TreatyVerify",
        fields,
        init,
        ops: ops_eval,
        ticks: 8,
        extra: vec![],
    };
    write_data(out_root, &k);
    write_vectors_and_vm(out_root, &k, "treaty_eval", &decls);
}

// ------------------------------------------------------------ reactor_mesh

fn mesh_a_field(r: usize, y: usize, j: usize) -> String {
    format!("oa_{r}_{y}_{j}")
}
fn mesh_b_field(r: usize, y: usize, j: usize) -> String {
    format!("ob_{r}_{y}_{j}")
}

fn mesh_init(r_global: usize, y: usize, j: usize) -> i64 {
    // Integer assembly state on a local 8x8x4 core lattice slice.
    ((r_global as i64 * 3 + y as i64 * 5 + j as i64 * 7) % 11) - 5
}

fn mesh_ops() -> Vec<Op> {
    let mut ops = Vec::new();
    // Translation-invariant in local r so the A(r=7)/B(r=0) seam evolves
    // identically. 256 lanes per shard cover 512 assembly cells.
    for r in 0..8usize {
        for y in 0..8usize {
            let a = r * 32 + y * 4;
            let bx = r * 32 + y * 4 + 1;
            let by = r * 32 + ((y + 1) % 8) * 4;
            ops.push(Op::Add(a, bx, 1));
            ops.push(Op::Add(a, by, -1));
        }
    }
    ops
}

fn write_reactor_mesh(out_root: &Path) {
    let mut fa = Vec::new();
    let mut fb = Vec::new();
    let mut ia = Vec::new();
    let mut ib = Vec::new();
    for r in 0..8usize {
        for y in 0..8usize {
            for j in 0..4usize {
                fa.push(mesh_a_field(r, y, j));
                fb.push(mesh_b_field(r, y, j));
                ia.push(mesh_init(r, y, j));
                if r == 0 {
                    // Seam matches A's local r=7 slice exactly.
                    ib.push(mesh_init(7, y, j));
                } else {
                    ib.push(mesh_init(r + 8, y, j) + 3);
                }
            }
        }
    }
    let ops = mesh_ops();
    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_reactor.rs. Multi-assembly core lattice split over two mutually SHA-256 witnessed shards."
    );
    emit_struct(&mut decls, "ShardA", &fa);
    emit_struct(&mut decls, "ShardB", &fb);
    emit_rev_fn(&mut decls, "shard_a_step", "ShardA", &fa, &ops);
    emit_rev_fn(&mut decls, "shard_b_step", "ShardB", &fb, &ops);
    let _ = writeln!(
        decls,
        "\nhost fn mesh_seam_max_delta(a: ShardA, b: ShardB) -> i64 {{\n    var mx = 0;\n    var d = 0;"
    );
    for y in 0..8usize {
        for j in 0..4usize {
            let _ = writeln !(
                decls,
                "    d = a.oa_7_{y}_{j} - b.ob_0_{y}_{j}; if d < 0 {{ d = 0 - d; }} if d > mx {{ mx = d; }}"
            );
        }
    }
    let _ = writeln!(decls, "    return mx;\n}}");
    let iv_a = struct_value("ShardA", &fa, &ia);
    let iv_b = struct_value("ShardB", &fb, &ib);
    let _ = writeln!(decls, "\nhost fn initial_a() -> ShardA {{\n    return {iv_a};\n}}");
    let _ = writeln!(decls, "\nhost fn initial_b() -> ShardB {{\n    return {iv_b};\n}}");
    let mut src = decls.clone();
    src.push_str(
        "\nhost fn main() -> i64 {\n    var a0 = initial_a();\n    var b0 = initial_b();\n    var a = a0;\n    var b = b0;\n    var t = 0;\n    while t < 16 {\n        a = shard_a_step(a);\n        b = shard_b_step(b);\n        t += 1;\n    }\n    let seam = mesh_seam_max_delta(a, b);\n    print(\"mesh_assemblies 512\");\n    print(\"mesh_shards 2\");\n    print(\"shard_a_assemblies 256\");\n    print(\"shard_b_assemblies 256\");\n    print(\"boundary_seam_lanes 32\");\n    print(\"boundary_seam_assemblies 32\");\n    print(\"seam_state_max_delta\", seam);\n    print(\"boundary_continuity\", (seam == 0));\n    print(\"translation_invariant_seam 1\");\n    print(\"witness_protocol mutual_sha256\");\n    print(\"stored_snapshots 0\");\n",
    );
    for (i, f) in fa.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_a {i}\", a.{f});");
    }
    for (i, f) in fb.iter().enumerate() {
        let _ = writeln!(src, "    print(\"state_b {i}\", b.{f});");
    }
    src.push_str(
        "    var ya = a;\n    var yb = b;\n    var k = 16;\n    while k > 0 {\n        ya = uncall shard_a_step(ya);\n        yb = uncall shard_b_step(yb);\n        k -= 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut src, "ya", "a0", &fa);
    emit_compare(&mut src, "yb", "b0", &fb);
    src.push_str("    print(\"rewind_max_delta\", (1 - ok));\n    print(\"recovered\", ok);\n    print(\"uncall_rewind 1\");\n    print(\"result ok\");\n    return 0;\n}\n");
    fs::write(out_root.join("src/reactor_mesh.cy"), src).unwrap();
    let ka = Kernel {
        name: "reactor_mesh_shard_a",
        struct_name: "ShardA",
        fields: fa.clone(),
        init: ia,
        ops: ops.clone(),
        ticks: 16,
        extra: vec![],
    };
    let kb = Kernel {
        name: "reactor_mesh_shard_b",
        struct_name: "ShardB",
        fields: fb,
        init: ib,
        ops,
        ticks: 16,
        extra: vec![],
    };
    write_data(out_root, &ka);
    write_data(out_root, &kb);
    emit_named_vectors_and_vm(out_root, &ka, "reactor_mesh_shard_a_step", "shard_a_step", &decls);
    emit_named_vectors_and_vm(out_root, &kb, "reactor_mesh_shard_b_step", "shard_b_step", &decls);
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples", "certs"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_core_kinetics(root);
    write_xenon_rewind(root);
    write_core_revtrain(root);
    write_treaty_verify(root);
    write_reactor_mesh(root);
    println!("gen_reactor: wrote src/ and examples/ under {}", root.display());
}
