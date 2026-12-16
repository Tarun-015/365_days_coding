#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Version {
    major: u32,
    minor: u32,
    patch: u32,
}

fn main() {
    let mut versions = vec![
        Version { major: 1, minor: 10, patch: 0 },
        Version { major: 1, minor: 2, patch: 5 },
        Version { major: 2, minor: 0, patch: 0 },
        Version { major: 1, minor: 2, patch: 1 },
    ];

    versions.sort();
    for v in &versions {
        println!("{}.{}.{}", v.major, v.minor, v.patch);
    }

    println!("Latest: {:?}", versions.iter().max().unwrap());
}
