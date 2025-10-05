use std::{collections::BTreeMap, fmt::Display, fs::File, io::Read};

use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    file: String,
}

#[derive(Debug, PartialEq, Eq)]
struct Revert<T>(T);

impl<T> Revert<T> {
    pub fn new(t: T) -> Self {
        Self(t)
    }

    pub fn get(&self) -> &T {
        &self.0
    }
}

impl<T: PartialOrd> PartialOrd for Revert<T> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        match PartialOrd::partial_cmp(&self.0, &other.0) {
            Some(std::cmp::Ordering::Less) => Some(std::cmp::Ordering::Greater),
            Some(std::cmp::Ordering::Equal) => Some(std::cmp::Ordering::Equal),
            Some(std::cmp::Ordering::Greater) => Some(std::cmp::Ordering::Less),
            None => None,
        }
    }
}

impl<T: Ord> Ord for Revert<T> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match Ord::cmp(&self.0, &other.0) {
            std::cmp::Ordering::Less => std::cmp::Ordering::Greater,
            std::cmp::Ordering::Equal => std::cmp::Ordering::Equal,
            std::cmp::Ordering::Greater => std::cmp::Ordering::Less,
        }
    }
}

impl<T: Display> Display for Revert<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

fn main() {
    let args = Args::parse();

    let mut file = File::open(args.file).expect("cannot open file");
    let mut content = vec![];
    file.read_to_end(&mut content).expect("cannot read file");

    let result = stack_sizes::analyze_executable(&content).expect("cannot analyze file");

    println!("name\tsize\tstack");
    let mut top20 = BTreeMap::<Revert<u64>, String>::new();
    for function in result.defined {
        println!("{:?}\t{}\t{}", function.1.names(), function.1.size(), function.1.stack().unwrap_or_default());
        top20.insert(Revert::new(function.1.stack().unwrap_or_default()), format!("{:?}", function.1.names()));
    }

    println!("");
    println!("top 20:");
    println!("name\tstack");
    top20 = top20.into_iter().take(20).collect::<BTreeMap<_,_>>();
    for function in &top20 {
        println!("{}\t{}", function.0, function.1);
    }

    println!("");
    if let Some(max) = top20.iter().next() {
        println!("max: {}: {}", max.0, max.1);
    }
  
    println!("");
    println!("sum: {}", top20.iter().fold(0, |acc, x| acc + x.0.get()));
}
