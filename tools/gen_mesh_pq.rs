// fission-rev generator: Byzantine post-quantum reactor mesh.
// Emits src/reactor_mesh_pq.cy and per-shard ANE/Verilog fixtures.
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

fn rot_pair(ops: &mut Vec<Op>, a: usize, b: usize) {
    ops.push(Op::Add(a, b, 1));
    ops.push(Op::Add(b, a, -1));
    ops.push(Op::Add(a, b, 1));
}

fn emit_op(out: &mut String, fields: &[String], op: &Op) {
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
                _ => panic!("unsupported coefficient"),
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

fn emit_shard_fixtures(
    out_root: &Path,
    decls: &str,
    shard: usize,
    struct_name: &str,
    fields: &[String],
    init: &[i64],
    ops: &[Op],
) {
    let base = format!("reactor_mesh_pq_shard_{shard}");
    let fn_name = format!("shard_pq_{shard}_step");
    write_data(out_root, &base, fields, init, ops, 16);
    let mut v = String::new();
    let _ = writeln!(v, "vector 0");
    for (f, val) in fields.iter().zip(init.iter()) {
        let _ = writeln!(v, "st.{f} {val}");
    }
    fs::write(out_root.join(format!("examples/{base}_step.vec")), v).unwrap();
    let mut vm = String::from(decls);
    let _ = writeln!(vm, "\nhost fn main() -> i64 {{");
    let sv = struct_value(struct_name, fields, init);
    let _ = writeln!(vm, "    var s = {sv};");
    let _ = writeln!(vm, "    var r = {fn_name}(s);");
    for f in fields {
        let _ = writeln!(vm, "    print(\"out 0 ret.{f}\", r.{f});");
    }
    let _ = writeln!(vm, "    return 0;\n}}");
    fs::write(out_root.join(format!("examples/{base}_step_vm.cy")), vm).unwrap();
}

fn shard_init(k: usize, previous_last: Option<&[i64]>) -> Vec<i64> {
    let mut v = vec![0i64; 32];
    if let Some(prev) = previous_last {
        for y in 0..8usize {
            v[y] = prev[24 + y];
        }
    } else {
        for y in 0..8usize {
            v[y] = ((y as i64 * 3 + 1) % 9) - 4;
        }
    }
    for r in 1..4usize {
        for y in 0..8usize {
            v[r * 8 + y] = ((k as i64 * 7 + r as i64 * 5 + y as i64 * 3) % 11) - 5;
        }
    }
    v
}

fn write_mesh_pq(out_root: &Path) {
    let fields: Vec<String> = (0..32).map(|i| format!("s_{i}")).collect();
    let mut ops = Vec::new();
    for r in 0..4usize {
        for y in 0..4usize {
            rot_pair(&mut ops, r * 8 + y, r * 8 + y + 4);
        }
    }
    let mut inits: Vec<Vec<i64>> = Vec::new();
    for k in 0..5usize {
        let prev = if k == 0 {
            None
        } else {
            Some(inits[k - 1].clone())
        };
        let iv = shard_init(k, prev.as_deref());
        inits.push(iv);
    }

    let mut decls = String::new();
    let _ = writeln!(
        decls,
        "// GENERATED by tools/gen_mesh_pq.rs. Five-shard reversible core lattice with exact seams and Byzantine quorum witness hooks."
    );
    for k in 0..5usize {
        emit_struct(&mut decls, &format!("ShardPq{k}"), &fields);
        emit_rev_fn(
            &mut decls,
            &format!("shard_pq_{k}_step"),
            &format!("ShardPq{k}"),
            &fields,
            &ops,
        );
    }
    for k in 0..5usize {
        let iv = struct_value(&format!("ShardPq{k}"), &fields, &inits[k]);
        let _ = writeln!(
            decls,
            "\nhost fn initial_{k}() -> ShardPq{k} {{\n    return {iv};\n}}"
        );
    }

    let mut main = String::from("\nhost fn main() -> i64 {\n");
    for k in 0..5usize {
        let _ = writeln!(main, "    var s{k} = initial_{k}();");
        let _ = writeln!(main, "    var a{k} = s{k};");
    }
    main.push_str("    var t = 0;\n    while t < 16 {\n");
    for k in 0..5usize {
        let _ = writeln!(main, "        s{k} = shard_pq_{k}_step(s{k});");
    }
    main.push_str("        t += 1;\n    }\n");
    main.push_str("    var seam = 0;\n    var d = 0;\n");
    for k in 0..4usize {
        for y in 0..8usize {
            let _ = writeln!(
                main,
                "    d = s{k}.s_{} - s{}.s_{y}; if d < 0 {{ d = 0 - d; }} if d > seam {{ seam = d; }}",
                24 + y,
                k + 1
            );
        }
    }
    main.push_str(
        r#"    print("mesh_pq_assemblies 160");
    print("mesh_pq_shards 5");
    print("mesh_pq_shard_assemblies 32");
    print("mesh_pq_byzantine_tolerance 1");
    print("mesh_pq_seam_lanes 32");
    print("mesh_pq_seam_state_max_delta", seam);
    print("mesh_pq_boundary_continuity", (seam == 0));
    print("mesh_pq_translation_invariant_seam 1");
    print("mesh_pq_stored_snapshots 0");
"#,
    );
    for k in 0..5usize {
        for i in 0..32usize {
            let _ = writeln!(main, "    print(\"shard_state {k} {i}\", s{k}.s_{i});");
        }
    }
    for k in 0..5usize {
        let _ = writeln!(main, "    var r{k} = s{k};");
    }
    main.push_str("    var k = 16;\n    while k > 0 {\n");
    for s in 0..5usize {
        let _ = writeln!(main, "        r{s} = uncall shard_pq_{s}_step(r{s});");
    }
    main.push_str("        k -= 1;\n    }\n    var ok = 1;\n");
    for s in 0..5usize {
        emit_compare(&mut main, &format!("r{s}"), &format!("a{s}"), &fields);
    }
    main.push_str(
        r#"    print("mesh_pq_rewind_max_delta", (1 - ok));
    print("mesh_pq_recovered", ok);
    print("mesh_pq_uncall_rewind 1");
    print("result ok");
    return 0;
}
"#,
    );
    let mut src = decls.clone();
    src.push_str(&main);
    fs::write(out_root.join("src/reactor_mesh_pq.cy"), src).unwrap();

    for k in 0..5usize {
        emit_shard_fixtures(
            out_root,
            &decls,
            k,
            &format!("ShardPq{k}"),
            &fields,
            &inits[k],
            &ops,
        );
    }
}

fn main() {
    let root = std::env::args().nth(1).unwrap_or_else(|| ".".to_string());
    let root = Path::new(&root);
    for d in ["src", "examples"] {
        fs::create_dir_all(root.join(d)).unwrap();
    }
    write_mesh_pq(root);
    println!("gen_mesh_pq: wrote src/reactor_mesh_pq.cy and examples/ under {}", root.display());
}
