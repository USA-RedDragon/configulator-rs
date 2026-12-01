use configulator::{serde_loader, Configulator, FileOptions};
use docs_examples::custom_types::Worker;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = args
        .first()
        .map_or("docs-examples/data/worker.yaml", |p| p.as_str());
    let result = Configulator::<Worker>::new()
        .with_file(FileOptions {
            explicit: Some(path.into()),
            ..FileOptions::new(serde_loader(|s| serde_yaml_ng::from_str(s)))
        })
        .load_without_validation();
    match result {
        Ok(w) => println!(
            "level={} listen={} timeout={:?} data-dir={} token id={}",
            w.level,
            w.listen,
            w.timeout,
            w.data_dir.display(),
            w.token.id()
        ),
        Err(e) => println!("{e}"),
    }
}
