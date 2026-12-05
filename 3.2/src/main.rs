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

    fn has_tree(&self, x: i64, y: i64) -> Result<bool> {
        if x < 0 ||
           x >= self.width()? as i64 ||
           y < 0 ||
           y >= self.height() as i64 {
            return Ok(false)
        }

        let x = x as usize; // Known positive and small
        let y = y as usize; // "

        let tree = self
            .inner
            .get(y).unwrap()
            .get(x).unwrap();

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

    fn is_square(&self, x_nw: i64, y_nw: i64, x_se: i64, y_se: i64) -> Result<bool> {
        // if (x_nw, y_nw, x_se, y_se) != (1, 0, 3, 4) { return Ok(false); }

        let xd = x_se - x_nw;
        let yd = y_se - y_nw;
        let delta_from_orthogonal = ((y_se - y_nw) - (x_se - x_nw)) / 2;

        let x_ne = x_se + delta_from_orthogonal;
        let x_sw = x_nw - delta_from_orthogonal;

        let y_ne = y_nw + delta_from_orthogonal;
        let y_sw = y_se - delta_from_orthogonal;

        // This deals with rounding errors.
        if (y_se - y_nw) != (x_ne - x_sw) { return Ok(false)}

        let nw = self.has_tree(x_nw, y_nw)?;
        let ne = self.has_tree(x_ne, y_ne)?;
        let sw = self.has_tree(x_sw, y_sw)?;
        let se = self.has_tree(x_se, y_se)?;
        
        let result = nw && ne && sw && se;
        println!("d:{delta_from_orthogonal} ({x_nw},{y_nw}) ({x_ne},{y_ne}) ({x_sw},{y_sw}) ({x_se},{y_se}) -> {result}");

        Ok(result)
    }
}

// .#..
// ...#
// #...
// ..#.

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
    let height = map.height() as i64;
    let width = map.width()? as i64;
    let mut count = 0;

    for x in 0..width {
        for y in 0..height {
            for xf in x..width {
                for yf in (y+1)..height {
                    if map.is_square(x, y, xf, yf)? {
                        println!("Square found at {},{} {},{}", x, y, xf, yf);
                        count += 1
                    }
                }
            }
        }
    }

    println!("{count}");

    Ok(())
}
