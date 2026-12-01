//! Suite `criterion` do NFR-1: novo jogo, carregar e um dia cheio (>= 100
//! partidas) do pack nacional. Os tetos sao verificados por `uaifoot bench`.

// o bench le o pack em disco
#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::expect_used
)]

use std::fs;
use std::ops::ControlFlow;
use std::path::Path;

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use uaifoot_engine::{
    FixedSaveOptions, ModoAvanco, ModoJogo, PackFiles, build_pack, load, new_game, run_until,
};

fn read_dir(dir: &Path, prefix: &str, files: &mut PackFiles) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            read_dir(&entry.path(), &format!("{name}/"), files);
        } else if let Ok(bytes) = fs::read(entry.path()) {
            files.insert(name, bytes);
        }
    }
}

fn engine(c: &mut Criterion) {
    let mut files = PackFiles::new();
    read_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/sample"),
        "",
        &mut files,
    );
    let (pack, _) = build_pack(&files).expect("pack data/sample");
    let options = || FixedSaveOptions {
        pack_id: String::new(),
        seed: 42,
        modo: ModoJogo::Carreira,
        selecao_alvo: None,
    };
    c.bench_function("new_game", |b| b.iter(|| new_game(&pack, 42, options())));

    // para na vespera do primeiro dia com 100+ partidas e guarda o save
    let mut session = new_game(&pack, 42, options()).expect("new_game");
    let mut days = std::collections::BTreeMap::new();
    for (_, f) in session.sim_state().world.partidas.iter() {
        *days.entry(f.data).or_insert(0usize) += 1;
    }
    let (&full_day, _) = days
        .iter()
        .find(|(_, n)| **n >= 100)
        .expect("nenhum dia com 100+ partidas");
    let eve = full_day.add_days(-1).expect("vespera");
    run_until(&mut session, ModoAvanco::AteData(eve), |_| {
        ControlFlow::Continue(())
    })
    .expect("run_until");
    let saved = session.save().expect("save");
    c.bench_function("load", |b| b.iter(|| load(&saved)));
    c.bench_function("full_day", |b| {
        b.iter_batched(
            || load(&saved),
            |s| s.map(|mut s| s.advance()),
            BatchSize::LargeInput,
        );
    });
}

criterion_group!(benches, engine);
criterion_main!(benches);
