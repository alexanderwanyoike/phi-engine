//! Runs the trial and prints the facts for the ADR.
use std::{fs, path::Path, time::Instant};

use shader_composer_trial::{
    built, glsl_es, oil, parse, validate, wesl_composer, BUILD_TIMING, OIL_LIGHTING, OIL_PBR,
    WESL_LIGHTING, WESL_PBR,
};

fn median_us(mut f: impl FnMut()) -> u128 {
    let mut times: Vec<u128> = (0..21)
        .map(|_| {
            let start = Instant::now();
            f();
            start.elapsed().as_micros()
        })
        .collect();
    times.sort_unstable();
    times[times.len() / 2]
}

fn check(name: &str, wgsl: &str, full: bool) {
    let module = parse(wgsl).unwrap_or_else(|e| panic!("{name}: naga cannot parse:\n{e}"));
    let info = validate(&module).unwrap_or_else(|e| panic!("{name}: naga cannot validate: {e}"));
    let vs = glsl_es(&module, &info, naga::ShaderStage::Vertex, "vs_main");
    let fs = glsl_es(&module, &info, naga::ShaderStage::Fragment, "fs_main");
    let glsl = match (&vs, &fs) {
        (Ok(v), Ok(f)) => format!("GLSL ES 3.00 ok ({} + {} bytes)", v.len(), f.len()),
        _ => format!("GLSL ES 3.00 fails: {:?} {:?}", vs.err(), fs.err()),
    };
    println!(
        "  {name} (full={full}): {} bytes WGSL, naga 30 validates, {glsl}",
        wgsl.len()
    );
}

fn oil_sources<'a>(lighting: &'a str, pbr: &'a str) -> (oil::Source<'a>, oil::Source<'a>) {
    (
        oil::Source { path: "shaders/naga_oil/lighting.wgsl", text: lighting },
        oil::Source { path: "shaders/naga_oil/pbr3d.wgsl", text: pbr },
    )
}

fn break_lighting(text: &str, bad: &str) -> String {
    text.replace("let f = fresnel_schlick(h_dot_v, f0);", bad)
}

fn main() {
    println!("== Build-time composition (build.rs)\n{BUILD_TIMING}");
    for (name, wgsl, full) in [
        ("naga_oil Standard", built::OIL_STANDARD, false),
        ("naga_oil Full", built::OIL_FULL, true),
        ("WESL Standard", built::WESL_STANDARD, false),
        ("WESL Full", built::WESL_FULL, true),
    ] {
        check(name, wgsl, full);
    }

    println!("\n== Run-time composition (sources in memory), median of 21");
    println!("  naga_oil: compose to a naga module (naga_oil validates each module and the result)");
    println!("  WESL: compose to WGSL text, then naga parses and validates it");
    for full in [false, true] {
        let (l, p) = oil_sources(OIL_LIGHTING, OIL_PBR);
        let oil_us = median_us(|| {
            oil::compose_module(&l, &p, full).unwrap();
        });
        let wesl_only_us = median_us(|| {
            wesl_composer::compose_virtual(WESL_LIGHTING, WESL_PBR, full).unwrap();
        });
        let wesl_us = median_us(|| {
            let wgsl = wesl_composer::compose_virtual(WESL_LIGHTING, WESL_PBR, full).unwrap();
            let module = parse(&wgsl).unwrap();
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::all(),
            )
            .validate(&module)
            .unwrap();
        });
        println!(
            "  full={full}: naga_oil {oil_us} us, WESL with naga {wesl_us} us (WESL alone {wesl_only_us} us)"
        );
    }

    let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/composed");
    fs::create_dir_all(&out).unwrap();
    fs::write(out.join("oil_standard.wgsl"), built::OIL_STANDARD).unwrap();
    fs::write(out.join("oil_full.wgsl"), built::OIL_FULL).unwrap();
    fs::write(out.join("wesl_standard.wgsl"), built::WESL_STANDARD).unwrap();
    fs::write(out.join("wesl_full.wgsl"), built::WESL_FULL).unwrap();
    println!("  composed WGSL written to {}", out.display());

    // Full has the storage buffer, so WebGL2 cannot take it. This shows that the define reaches the output.
    println!("\n== Errors");
    let cases = [
        ("unknown function in the imported module", "let f = fresnel_schlik(h_dot_v, f0);"),
        ("type error in the imported module", "let f: f32 = fresnel_schlick(h_dot_v, f0);"),
    ];
    for (what, bad) in cases {
        println!("\n--- {what}: naga_oil");
        let broken = break_lighting(OIL_LIGHTING, bad);
        let (l, p) = oil_sources(&broken, OIL_PBR);
        match oil::compose_module(&l, &p, false) {
            Ok(_) => println!("(no error)"),
            Err(e) => println!("{e}"),
        }

        println!("--- {what}: WESL (files on disk, as in build.rs)");
        let dir = out.join("broken_wesl");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("lighting.wesl"), break_lighting(WESL_LIGHTING, bad)).unwrap();
        fs::write(dir.join("pbr3d.wesl"), WESL_PBR).unwrap();
        match wesl_composer::compose_dir(&dir, false) {
            Err(e) => println!("{e}"),
            Ok(result) => {
                let wgsl = result.to_string();
                println!("(WESL gives no error; naga parses the composed WGSL)");
                match parse(&wgsl).and_then(|m| validate(&m).map(|_| ())) {
                    Ok(()) => println!("(no error from naga either)"),
                    Err(e) => println!("{e}"),
                }
            }
        }
    }

    println!("\n--- unknown function in the imported module: WESL (sources in memory)");
    let broken = break_lighting(WESL_LIGHTING, "let f = fresnel_schlik(h_dot_v, f0);");
    match wesl_composer::compose_virtual(&broken, WESL_PBR, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }

    let main_bad = "let n = normalize(in.world_normal);";
    let main_typo = "let n = normalise(in.world_normal);";
    println!("\n--- unknown function in the main shader: naga_oil");
    let bad_pbr = OIL_PBR.replace(main_bad, main_typo);
    let (l, p) = oil_sources(OIL_LIGHTING, &bad_pbr);
    match oil::compose_module(&l, &p, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }
    println!("--- unknown function in the main shader: WESL (files on disk)");
    let dir = out.join("broken_main_wesl");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("lighting.wesl"), WESL_LIGHTING).unwrap();
    fs::write(dir.join("pbr3d.wesl"), WESL_PBR.replace(main_bad, main_typo)).unwrap();
    match wesl_composer::compose_dir(&dir, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }

    println!("\n--- import of an item that the module does not have, and a call to it: naga_oil");
    let bad_pbr = OIL_PBR
        .replace("fresnel_schlick}", "fresnel_schlick, missing_fn}")
        .replace(main_bad, "let n = normalize(in.world_normal) * missing_fn();");
    let (l, p) = oil_sources(OIL_LIGHTING, &bad_pbr);
    match oil::compose_module(&l, &p, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }
    println!("--- import of an item that the module does not have, and a call to it: WESL (files on disk)");
    let dir = out.join("broken_import_wesl");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("lighting.wesl"), WESL_LIGHTING).unwrap();
    fs::write(
        dir.join("pbr3d.wesl"),
        WESL_PBR
            .replace("fresnel_schlick}", "fresnel_schlick, missing_fn}")
            .replace(main_bad, "let n = normalize(in.world_normal) * missing_fn();"),
    )
    .unwrap();
    match wesl_composer::compose_dir(&dir, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }
    println!("--- import of an item that the module does not have, and a call to it: WESL (sources in memory)");
    let bad_pbr = WESL_PBR
        .replace("fresnel_schlick}", "fresnel_schlick, missing_fn}")
        .replace(main_bad, "let n = normalize(in.world_normal) * missing_fn();");
    match wesl_composer::compose_virtual(WESL_LIGHTING, &bad_pbr, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }

    println!("\n--- unknown import item: naga_oil");
    let bad_pbr = OIL_PBR.replace("fresnel_schlick}", "fresnel_schlick, missing_fn}");
    let (l, p) = oil_sources(OIL_LIGHTING, &bad_pbr);
    match oil::compose_module(&l, &p, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }
    println!("--- unknown import item: WESL");
    let bad_pbr = WESL_PBR.replace("fresnel_schlick}", "fresnel_schlick, missing_fn}");
    match wesl_composer::compose_virtual(WESL_LIGHTING, &bad_pbr, false) {
        Ok(_) => println!("(no error)"),
        Err(e) => println!("{e}"),
    }
}
