use anyhow::bail;

fn color_to_int(c: char) -> anyhow::Result<i64> {
    let x = match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        c => bail!("Unknown color: {c}")
    };

    Ok(x)
}

fn main() -> anyhow::Result<()> {
    let stdin = std::io::stdin();

    let mut program = String::new();
    stdin.read_line(&mut program)?;
    let instructions = program
        .chars()
        .map(color_to_int)
        .collect::<anyhow::Result<Vec<_>>>()?;

    let mut position = 0;
    let mut distance = 0;

    for instruction in instructions {
        let mut delta: i64 = instruction - position;
        if delta <= 0 {
            delta = 6 + delta;
        }
        println!("p:{position} i:{instruction} d:{delta}");
        distance += delta;
        position = instruction;
    }

    println!("{distance}");

    Ok(())
}
