use std::collections::HashMap;


fn main() -> anyhow::Result<()> {
    let stdin = std::io::stdin();
    let mut map = HashMap::new();

    let mut line = String::new();
    while stdin.read_line(&mut line)? > 0{
        let num = line.trim().parse::<i64>()?;
        line.clear();

        map
          .entry(num)
          .and_modify(|x| *x += 1)
          .or_insert(1);
    }

    let mut results = map
        .into_iter()
        .collect::<Vec<(i64, i32)>>();
    results.sort_by_key(|kv| kv.1);
    results.reverse();
    let top_three_results = &results[0..3];

    let mut output = 1;
    for result in top_three_results {
        output *= result.0;
    }

    println!("{output}");

    Ok(())
}
