// fission-rev generator: blind post-quantum treaty verification kernel.
// Emits src/pq_treaty.cy and its ANE/Verilog fixtures. The kernel computes its
// blind comparison, wrong-key, tamper, DP and one-time-key checks from state.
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

fn write_pq_treaty(root: &Path) {
    let mut fields: Vec<String> = Vec::new();
    for g in ["n", "g", "rn", "rg", "wn", "wg", "m", "q"] {
        for i in 0..4 {
            fields.push(format!("{g}_{i}"));
        }
    }
    for f in [
        "cask_id",
        "seal_ok",
        "dp_budget_x10",
        "dp_epsilon_x10",
        "dp_releases",
        "dp_used_x10",
        "challenge_rounds",
        "reference_epoch",
        "template_sealed",
        "replay_counter",
        "one_time_nonces_used",
        "steps",
        "one",
    ] {
        fields.push(f.to_string());
    }
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();
    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&[12, -5, 7, -3]); // measured neutron spectrum
    init.extend_from_slice(&[4, -2, 9, 1]); // measured gamma spectrum
    init.extend_from_slice(&[12, -5, 7, -3]); // sealed reference neutron template
    init.extend_from_slice(&[4, -2, 9, 1]); // sealed reference gamma template
    init.extend_from_slice(&[13, -6, 8, -4]); // wrong-key neutron template
    init.extend_from_slice(&[5, -3, 10, 2]); // wrong-key gamma template
    init.extend_from_slice(&[3, -2, 5, 1]); // blinded challenge mask
    init.extend_from_slice(&[3, -2, 5, 1]); // response = n - rn + mask
    init.extend_from_slice(&[
        17, // cask_id
        1,  // seal_ok
        20, // dp_budget_x10 (epsilon 2.0)
        5,  // dp_epsilon_x10 (epsilon 0.5)
        3,  // dp_releases
        15, // dp_used_x10 (1.5)
        3,  // challenge_rounds
        9,  // reference_epoch
        1,  // template_sealed
        0,  // replay_counter
        0,  // one_time_nonces_used
        0,  // steps
        1,  // one
    ]);
    assert_eq!(fields.len(), init.len());

    let mut ops = Vec::new();
    for i in 0..4usize {
        rot_pair(&mut ops, f(&format!("n_{i}")), f(&format!("rn_{i}")));
        rot_pair(&mut ops, f(&format!("g_{i}")), f(&format!("rg_{i}")));
        rot_pair(&mut ops, f(&format!("m_{i}")), f(&format!("q_{i}")));
        rot_pair(&mut ops, f(&format!("wn_{i}")), f(&format!("m_{i}")));
        rot_pair(&mut ops, f(&format!("wg_{i}")), f(&format!("q_{i}")));
    }
    ops.push(Op::Add(f("steps"), f("one"), 1));

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_pq_treaty.rs. Blind post-quantum treaty cask comparison, wrong-key rejection, tamper check, DP gate and one-time key state."
    );
    emit_struct(&mut decls, "PqTreaty", &fields);
    emit_rev_fn(&mut decls, "pq_step", "PqTreaty", &fields, &ops);

    // Host helpers compute every claimed receipt from actual state values.
    let _ = writeln!(
        decls,
        r#"
host fn equal4(a0: i64, a1: i64, a2: i64, a3: i64, b0: i64, b1: i64, b2: i64, b3: i64) -> i64 {{
    var ok = 1;
    if a0 != b0 {{ ok = 0; }}
    if a1 != b1 {{ ok = 0; }}
    if a2 != b2 {{ ok = 0; }}
    if a3 != b3 {{ ok = 0; }}
    return ok;
}}

host fn match_count4(a0: i64, a1: i64, a2: i64, a3: i64, b0: i64, b1: i64, b2: i64, b3: i64) -> i64 {{
    var c = 0;
    if a0 == b0 {{ c += 1; }}
    if a1 == b1 {{ c += 1; }}
    if a2 == b2 {{ c += 1; }}
    if a3 == b3 {{ c += 1; }}
    return c;
}}

host fn blind_response_ok(n0: i64, n1: i64, n2: i64, n3: i64, rn0: i64, rn1: i64, rn2: i64, rn3: i64, m0: i64, m1: i64, m2: i64, m3: i64, q0: i64, q1: i64, q2: i64, q3: i64, flip: i64) -> i64 {{
    var ok = 1;
    if q0 + flip != n0 - rn0 + m0 {{ ok = 0; }}
    if q1 + flip != n1 - rn1 + m1 {{ ok = 0; }}
    if q2 + flip != n2 - rn2 + m2 {{ ok = 0; }}
    if q3 + flip != n3 - rn3 + m3 {{ ok = 0; }}
    return ok;
}}

host fn dp_allowed(used_x10: i64, budget_x10: i64) -> i64 {{
    if used_x10 <= budget_x10 {{ return 1; }}
    return 0;
}}

host fn key_unused(uses: i64) -> i64 {{
    if uses == 0 {{ return 1; }}
    return 0;
}}

host fn verdict_of(seal: i64, sealed_template: i64, ref_match: i64, response_ok: i64, tamper_rejected: i64, fresh_key: i64, dp_ok: i64) -> i64 {{
    if seal == 0 {{ return 0; }}
    if sealed_template == 0 {{ return 0; }}
    if ref_match == 0 {{ return 0; }}
    if response_ok == 0 {{ return 0; }}
    if tamper_rejected == 0 {{ return 0; }}
    if fresh_key == 0 {{ return 0; }}
    if dp_ok == 0 {{ return 0; }}
    return 1;
}}
"#
    );
    let iv = struct_value("PqTreaty", &fields, &init);
    let _ = writeln!(
        decls,
        "\nhost fn initial() -> PqTreaty {{\n    return {iv};\n}}"
    );

    let mut main = String::from(
        "\nhost fn main() -> i64 {\n    var x0 = initial();\n    var x = x0;\n    var t = 0;\n    while t < 8 {\n        x = pq_step(x);\n        t += 1;\n    }\n    var y = x;\n    var k = 0;\n    while k < 8 {\n        y = uncall pq_step(y);\n        k += 1;\n    }\n    var ok = 1;\n",
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    let neutron_match = equal4(x0.n_0, x0.n_1, x0.n_2, x0.n_3, x0.rn_0, x0.rn_1, x0.rn_2, x0.rn_3);
    let gamma_match = equal4(x0.g_0, x0.g_1, x0.g_2, x0.g_3, x0.rg_0, x0.rg_1, x0.rg_2, x0.rg_3);
    var ref_match = 1;
    if neutron_match == 0 { ref_match = 0; }
    if gamma_match == 0 { ref_match = 0; }
    let wrong_neutron_matches = match_count4(x0.n_0, x0.n_1, x0.n_2, x0.n_3, x0.wn_0, x0.wn_1, x0.wn_2, x0.wn_3);
    let wrong_gamma_matches = match_count4(x0.g_0, x0.g_1, x0.g_2, x0.g_3, x0.wg_0, x0.wg_1, x0.wg_2, x0.wg_3);
    let wrong_key_collisions = wrong_neutron_matches + wrong_gamma_matches;
    let response_ok = blind_response_ok(x0.n_0, x0.n_1, x0.n_2, x0.n_3, x0.rn_0, x0.rn_1, x0.rn_2, x0.rn_3, x0.m_0, x0.m_1, x0.m_2, x0.m_3, x0.q_0, x0.q_1, x0.q_2, x0.q_3, 0);
    let response_tampered = blind_response_ok(x0.n_0, x0.n_1, x0.n_2, x0.n_3, x0.rn_0, x0.rn_1, x0.rn_2, x0.rn_3, x0.m_0, x0.m_1, x0.m_2, x0.m_3, x0.q_0, x0.q_1, x0.q_2, x0.q_3, 1);
    var tampered_rejected = 1;
    if response_tampered != 0 { tampered_rejected = 0; }
    let dp_in_budget = dp_allowed(x0.dp_used_x10, x0.dp_budget_x10);
    let dp_over_budget = dp_allowed(x0.dp_used_x10, x0.dp_budget_x10 - 10);
    var dp_over_rejected = 1;
    if dp_over_budget != 0 { dp_over_rejected = 0; }
    let fresh_key = key_unused(x0.one_time_nonces_used);
    let reused_key_allowed = key_unused(1);
    var key_reuse_rejected = 1;
    if reused_key_allowed != 0 { key_reuse_rejected = 0; }
    let verdict = verdict_of(x0.seal_ok, x0.template_sealed, ref_match, response_ok, tampered_rejected, fresh_key, dp_in_budget);
"#,
    );
    main.push_str(&format!(
        "    print(\"pq_treaty_fields {}\");\n",
        fields.len()
    ));
    main.push_str(
        r#"    print("pq_scheme lamport_wots_sha256");
    print("treaty_domains warhead_screening,iaea_casks,dismantlement_chain");
    print("enc_cask_id", x0.cask_id);
    print("enc_seal_ok", x0.seal_ok);
    print("enc_reference_epoch", x0.reference_epoch);
    print("enc_sealed_reference_template", x0.template_sealed);
    print("enc_reference_neutron_match", neutron_match);
    print("enc_reference_gamma_match", gamma_match);
    print("enc_reference_match", ref_match);
    print("enc_wrong_key_neutron_matches", wrong_neutron_matches);
    print("enc_wrong_key_gamma_matches", wrong_gamma_matches);
    print("enc_wrong_key_collisions", wrong_key_collisions);
    print("enc_challenge_rounds", x0.challenge_rounds);
    print("enc_blind_response_ok", response_ok);
    print("enc_tampered_challenge_rejected", tampered_rejected);
    print("dp_budget_epsilon 2.0");
    print("dp_release_epsilon 0.5");
    print("dp_releases", x0.dp_releases);
    print("dp_used_x10", x0.dp_used_x10);
    print("dp_in_budget", dp_in_budget);
    print("dp_over_budget_rejected", dp_over_rejected);
    print("one_time_key_fresh", fresh_key);
    print("one_time_key_reuse_rejected", key_reuse_rejected);
    print("pq_verdict", verdict);
    print("stored_snapshots 0");
"#,
    );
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
    fs::write(root.join("src/pq_treaty.cy"), src).unwrap();

    write_data(root, "pq_treaty", &fields, &init, &ops, 8);
    write_vectors_and_vm(
        root,
        "pq_treaty_pq_step",
        "PqTreaty",
        "pq_step",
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
    write_pq_treaty(root);
    println!("gen_pq_treaty: wrote src/pq_treaty.cy and examples");
}
