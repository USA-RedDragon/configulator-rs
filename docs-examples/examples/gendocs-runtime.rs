use configulator::Configulator;
use docs_examples::gendocs::GendocsConfig;

fn main() {
    let sample = Configulator::<GendocsConfig>::sample_config();
    println!("sample_config():");
    println!("{}", sample.lines().take(3).collect::<Vec<_>>().join("\n"));
    let schema = Configulator::<GendocsConfig>::json_schema();
    println!("json_schema():");
    println!("{}", schema.lines().take(3).collect::<Vec<_>>().join("\n"));
    let defaults = Configulator::<GendocsConfig>::defaults_only().expect("defaults parse");
    println!("print_config():");
    print!("{}", defaults.print_config());
}
