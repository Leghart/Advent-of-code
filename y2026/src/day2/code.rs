#[allow(dead_code)]
fn load_data() -> String {
    std::fs::read_to_string(file!().replace("/code.rs", "/data.txt"))
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

const WAY: &str = "roygbv";

pub fn part1() -> Option<usize> {
    let data = load_data();

    let mut position = 0usize;
    let mut total = 0usize;

    for to_find in data.chars() {
        let target = WAY.find(to_find)?;
        let distance = (target + WAY.len() - position) % WAY.len();
        let distance = if distance == 0 { WAY.len() } else { distance };

        total += distance;
        position = target;
    }

    Some(total)
}

pub fn part2() -> Option<usize> {
    None
}
