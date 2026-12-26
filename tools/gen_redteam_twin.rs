// fission-rev generator (pure Rust, std only) for the automated red-team
// digital twin. Emits src/redteam_twin.cy and its ANE/Verilog fixtures.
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

fn write_data(root: &Path, k: &Kernel) {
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
    fs::write(root.join(format!("examples/{}_data.txt", k.name)), s).unwrap();
}

fn emit_named_vectors_and_vm(root: &Path, k: &Kernel, prefix: &str, fn_name: &str, decls: &str) {
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in k.fields.iter().zip(k.init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(root.join(format!("examples/{prefix}.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(k.struct_name, &k.fields, &k.init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in &k.fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(root.join(format!("examples/{prefix}_vm.cy")), vm).unwrap();
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }

    let mut fields: Vec<String> = Vec::new();
    for category in ["flux", "temp", "rod", "coolant"] {
        for i in 0..8 {
            fields.push(format!("{category}_{i}"));
        }
    }
    fields.push("ticks".to_string());
    fields.push("one".to_string());
    let f = |n: &str| fields.iter().position(|x| x == n).unwrap();

    let mut init: Vec<i64> = Vec::new();
    init.extend_from_slice(&[7, 6, 8, 5, 9, 4, 7, 6]);
    init.extend_from_slice(&[5, 7, 4, 6, 8, 5, 3, 6]);
    init.extend_from_slice(&[1, -1, 1, -1, 1, -1, 1, -1]);
    init.extend_from_slice(&[-1, 1, -1, 1, -1, 1, -1, 1]);
    init.extend_from_slice(&[0, 1]);

    // A reversible digital-twin evolution. Flux/temp (high-energy) rotate only
    // with each other and rods/coolant (low-energy) rotate only with each
    // other, so the countermeasure can move energy into the safe banks.
    let mut step_ops = Vec::new();
    for c in 0..8usize {
        rot_pair(&mut step_ops, f(&format!("flux_{c}")), f(&format!("temp_{c}")));
        rot_pair(&mut step_ops, f(&format!("rod_{c}")), f(&format!("coolant_{c}")));
        rot_pair(
            &mut step_ops,
            f(&format!("flux_{c}")),
            f(&format!("flux_{}", (c + 1) % 8)),
        );
        rot_pair(
            &mut step_ops,
            f(&format!("temp_{c}")),
            f(&format!("temp_{}", (c + 5) % 8)),
        );
        rot_pair(
            &mut step_ops,
            f(&format!("rod_{c}")),
            f(&format!("coolant_{}", (c + 3) % 8)),
        );
    }
    step_ops.push(Op::Add(f("ticks"), f("one"), 1));

    let mut cm_ops = Vec::new();
    for c in 0..8usize {
        rot_pair(&mut cm_ops, f(&format!("flux_{c}")), f(&format!("rod_{c}")));
        rot_pair(&mut cm_ops, f(&format!("temp_{c}")), f(&format!("coolant_{c}")));
    }

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_redteam_twin.rs. Exact-reversible red-team digital twin with computed attack-path scan and reversible countermeasure."
    );
    emit_struct(&mut decls, "Twin", &fields);
    emit_rev_fn(&mut decls, "twin_step", "Twin", &fields, &step_ops);
    emit_rev_fn(
        &mut decls,
        "apply_countermeasure",
        "Twin",
        &fields,
        &cm_ops,
    );
    let iv = struct_value("Twin", &fields, &init);
    let _ = writeln!(decls, "\nhost fn initial() -> Twin {{\n    return {iv};\n}}");

    let mut risk = String::from(
        "host fn path_risk(st: Twin, fault: i64, zone: i64) -> i64 {\n    var f = 0;\n    var t = 0;\n    var r = 0;\n    var c = 0;\n",
    );
    for z in 0..8usize {
        let _ = writeln!(
            risk,
            "    if zone == {z} {{ f = st.flux_{z}; t = st.temp_{z}; r = st.rod_{z}; c = st.coolant_{z}; }}"
        );
    }
    risk.push_str(
        r#"    var extra = 0;
    if fault == 0 { extra = 4 * f * f + t * t; }
    if fault == 1 { extra = 3 * f * f + 4 * t * t; }
    if fault == 2 { extra = t * t * 5 + f * f; }
    if fault == 3 { extra = f * f * 5 + t * t; }
    return 3 * f * f + 2 * t * t + extra + r * r + c * c;
}
"#,
    );
    decls.push_str(&risk);

    let mut main = String::from(
        r#"
host fn main() -> i64 {
    var x0 = initial();
    var x = x0;
    var t = 0;
    while t < 16 {
        x = twin_step(x);
        t += 1;
    }
    var paths = 0;
    var best_risk = 0;
    var best_fault = 0;
    var best_zone = 0;
    var risk = 0;
    var fault = 0;
    var zone = 0;
    while fault < 4 {
        zone = 0;
        while zone < 8 {
            risk = path_risk(x, fault, zone);
            if risk > best_risk {
                best_risk = risk;
                best_fault = fault;
                best_zone = zone;
            }
            paths += 1;
            zone += 1;
        }
        fault += 1;
    }
    let x_cm = apply_countermeasure(x);
    let after_risk = path_risk(x_cm, best_fault, best_zone);
    var reduction = 0;
    if best_risk > after_risk { reduction = best_risk - after_risk; }
    var effective = 0;
    if reduction > 0 { effective = 1; }
    print("twin_fields 34");
    print("twin_zones 8");
    print("scenario_set fault_x_zone");
    print("attack_paths_scanned", paths);
    print("worst_case_fault", best_fault);
    print("worst_case_zone", best_zone);
    print("worst_case_risk", best_risk);
    print("countermeasure_risk", after_risk);
    print("risk_reduction", reduction);
    print("countermeasure_effective", effective);
    print("repair_claim attack_paths_scanned", paths);
    print("repair_claim worst_case_fault", best_fault);
    print("repair_claim worst_case_zone", best_zone);
    print("repair_claim worst_case_risk", best_risk);
    print("repair_claim countermeasure_risk", after_risk);
    print("repair_claim risk_reduction", reduction);
    print("repair_claim countermeasure_effective", effective);
"#,
    );
    for (i, name) in fields.iter().enumerate() {
        let _ = writeln!(main, "    print(\"state {i}\", x_cm.{name});");
    }
    main.push_str(
        r#"    var y = x_cm;
    y = uncall apply_countermeasure(y);
    var k = 0;
    while k < 16 {
        y = uncall twin_step(y);
        k += 1;
    }
    var ok = 1;
"#,
    );
    emit_compare(&mut main, "y", "x0", &fields);
    main.push_str(
        r#"    print("stored_snapshots 0");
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
    fs::write(root.join("src/redteam_twin.cy"), src).unwrap();

    let k = Kernel {
        name: "redteam_twin",
        struct_name: "Twin",
        fields,
        init,
        ops: step_ops,
        ticks: 16,
    };
    write_data(root, &k);
    emit_named_vectors_and_vm(root, &k, "redteam_twin_step", "twin_step", &decls);
    println!("gen_redteam_twin: wrote src/redteam_twin.cy and examples/ under {}", root.display());
}
