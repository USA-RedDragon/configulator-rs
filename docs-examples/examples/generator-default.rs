use configulator::Configulator;
use docs_examples::generator::BadDefault;

fn main() {
    match Configulator::<BadDefault>::new().load_without_validation() {
        Ok(config) => println!("loaded {config:?}"),
        Err(e) => println!("error: {e}"),
    }
}
