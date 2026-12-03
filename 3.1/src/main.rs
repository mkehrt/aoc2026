use anyhow::{bail, format_err, Result};

#[derive(Debug)]
enum Tree {
    Tree,
    NoTree,
}

impl Tree {
    fn from_char(c: char) -> anyhow::Result<Tree> {
        let tree = match c {
            '.' => Tree::NoTree,
            '#' => Tree::Tree,
            c => bail!("Unknown character when parsing tree: {c}"),
        };

        Ok(tree)
    }
}

#[derive(Debug)]
struct Map {
    inner: Vec<Vec<Tree>>,
}

impl Map {
    fn new_from_strings(strings: &Vec<String>) -> Result<Self> {
        let mut inner = Vec::new();
        for string in strings {
            let map_line = string
                .trim()
                .chars()
                .map(Tree::from_char)
                .collect::<anyhow::Result<Vec<_>>>()?;
            inner.push(map_line);
        }
        Ok(Self { inner })
    }

    fn has_tree(&self, x: usize, y: usize) -> Result<bool> {
        let tree = self
            .inner
            .get(y).ok_or(format_err!("Index out of bounds"))?
            .get(x).ok_or(format_err!("Index out of bounds"))?;

        let has_tree = match tree {
            Tree::Tree => true,
            Tree::NoTree => false
        };

        Ok(has_tree)
    }

    fn height(&self) -> usize {
        self.inner.len()
    }

    fn width(&self) -> Result<usize> {
        let w =self.inner.get(0).ok_or(format_err!("Index out of bounds in width"))?.len();
        Ok(w)
    }
}

fn map_from_stdin(stdin: std::io::Stdin) -> Result<Map> {
    let mut strings = Vec::new();
    let mut string = String::new();
    while stdin.read_line(&mut string)? > 0 {
        strings.push(string.clone());
        string.clear()
    }

    let map = Map::new_from_strings(&strings)?;
    Ok(map)
}

fn main() -> Result<()> {
    let stdin = std::io::stdin();
    let map = map_from_stdin(stdin)?;
    println!("{map:?}");
    let height = map.height();
    let width = map.width()?;
    let mut count = 0;

    for x in 0..width {
        for y in 0..height {
            let remaining_x = width - x;
            let remaining_y = height - y;
            let remaining = remaining_x.min(remaining_y);
            for r in 1..remaining {
                let square = 
                    map.has_tree(x, y)? &&
                    map.has_tree(x, y + r)? &&
                    map.has_tree(x + r, y)? &&
                    map.has_tree(x + r, y + r)?;
                if square {
                    println!("Square found at {},{} {},{}", x, y, x + r, y + r);
                    count += 1
                }
            }
        }
    }

    println!("{count}");

    Ok(())
}
