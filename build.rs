//! icon for the exe. we write the resource straight as an object file so nobody needs rc or windres.

#[path = "src/icon.rs"]
mod icon;

fn w16(o: &mut Vec<u8>, v: &[u16]) {
    v.iter().for_each(|v| o.extend(v.to_le_bytes()));
}

fn w32(o: &mut Vec<u8>, v: &[u32]) {
    v.iter().for_each(|v| o.extend(v.to_le_bytes()));
}

/// the picture the way it sits inside an ico: bgra from the bottom up and an empty mask
fn dib(scale: usize) -> Vec<u8> {
    let n = 16 * scale;
    let px = icon::rgba(scale);
    let mask = n.div_ceil(32) * 4 * n;
    let mut o = vec![];
    w32(&mut o, &[40, n as u32, 2 * n as u32]);
    w16(&mut o, &[1, 32]);
    w32(&mut o, &[0, (px.len() + mask) as u32, 0, 0, 0, 0]);
    for row in px.chunks(n * 4).rev() {
        row.chunks(4).for_each(|p| o.extend([p[2], p[1], p[0], p[3]]));
    }
    o.resize(o.len() + mask, 0);
    o
}

fn object(machine: u16) -> Vec<u8> {
    let scales = [1usize, 2, 3, 4, 8];
    let imgs: Vec<Vec<u8>> = scales.iter().map(|s| dib(*s)).collect();
    let mut group = vec![];
    w16(&mut group, &[0, 1, imgs.len() as u16]);
    for (i, d) in imgs.iter().enumerate() {
        let n = (16 * scales[i]) as u8;
        group.extend([n, n, 0, 0]);
        w16(&mut group, &[1, 32]);
        w32(&mut group, &[d.len() as u32]);
        w16(&mut group, &[i as u16 + 1]);
    }
    // (type, number, data): 3 is a picture, 14 is the list of pictures
    let mut res: Vec<(u32, u32, Vec<u8>)> = imgs.into_iter().enumerate().map(|(i, d)| (3, i as u32 + 1, d)).collect();
    res.push((14, 1, group));

    const SUB: u32 = 0x8000_0000;
    let dir = |o: &mut Vec<u8>, n: usize| {
        w32(o, &[0, 0, 0]);
        w16(o, &[0, n as u16]);
    };
    let n = res.len();
    let icons = n - 1;
    let types = 16 + 2 * 8;
    let names = types + (16 + icons * 8) + (16 + 8);
    let entries = names + n * 24;
    let mut d = vec![];
    dir(&mut d, 2);
    w32(&mut d, &[3, SUB | types as u32, 14, SUB | (types + 16 + icons * 8) as u32]);
    dir(&mut d, icons);
    for (i, r) in res.iter().enumerate() {
        if r.0 == 14 {
            dir(&mut d, 1);
        }
        w32(&mut d, &[r.1, SUB | (names + i * 24) as u32]);
    }
    for i in 0..n {
        dir(&mut d, 1);
        w32(&mut d, &[1033, (entries + i * 16) as u32]);
    }
    let (mut data, mut rel) = (vec![], vec![]);
    for (_, _, b) in &res {
        rel.push(d.len() as u32);
        w32(&mut d, &[data.len() as u32, b.len() as u32, 0, 0]);
        data.extend(b);
        data.resize(data.len().next_multiple_of(8), 0);
    }

    let head = 20 + 2 * 40;
    let rel_at = head + d.len();
    let data_at = rel_at + rel.len() * 10;
    let mut o = vec![];
    w16(&mut o, &[machine, 2]);
    w32(&mut o, &[0, (data_at + data.len()) as u32, 2]);
    w16(&mut o, &[0, 0]);
    for (name, len, at, rat, rn) in [(b".rsrc$01", d.len(), head, rel_at, n), (b".rsrc$02", data.len(), data_at, 0, 0)]
    {
        o.extend(name);
        w32(&mut o, &[0, 0, len as u32, at as u32, rat as u32, 0]);
        w16(&mut o, &[rn as u16, 0]);
        w32(&mut o, &[0x4030_0040]);
    }
    o.extend(d);
    for r in rel {
        w32(&mut o, &[r, 1]);
        // address relative to the start of the image
        w16(&mut o, &[if machine == 0xAA64 { 2 } else { 3 }]);
    }
    o.extend(data);
    for (name, sec) in [(b".rsrc$01", 1u16), (b".rsrc$02", 2)] {
        o.extend(name);
        w32(&mut o, &[0]);
        w16(&mut o, &[sec, 0]);
        o.extend([3, 0]);
    }
    w32(&mut o, &[4]);
    o
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/icon.rs");
    println!("cargo:rerun-if-changed=web/icon.txt");
    println!("cargo:rerun-if-env-changed=SPACETEN_SITE");
    let var = |k: &str| std::env::var(k).unwrap_or_default();
    let machine = match var("CARGO_CFG_TARGET_ARCH").as_str() {
        "x86_64" => 0x8664,
        "aarch64" => 0xAA64,
        _ => return,
    };
    if var("CARGO_CFG_TARGET_OS") == "windows" {
        let p = std::path::Path::new(&var("OUT_DIR")).join("icon.o");
        std::fs::write(&p, object(machine)).unwrap();
        println!("cargo:rustc-link-arg-bins={}", p.display());
    }
}
