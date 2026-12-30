use rand::prelude::*;
use std::io;

const ONE: char = '1';
const TWO: char = '2';
const THREE: char = '3';
const FOUR: char = '4';
const FIVE: char = '5';
const SIX: char = '6';
const SEVEN: char = '7';
const EIGHT: char = '8';

const WIDTH: usize = 10;
const HEIGHT: usize = 10;
const NUM_MINES: usize = 10;

// Macro's
const MINES: char = '#';
// const FLAGS: char = 'F';
const SAFE: char = '.';

fn make_bomb_raster(bomb_raster: &mut Vec<Vec<char>>, x: usize, y: usize) -> Vec<Vec<char>> {
    let mut count: i32 = 0;

    for dx in -1..=1_isize {
        for dy in -1..=1_isize {
            if dx == 0 && dy == 0 {
                continue;
            }

            // 1. Calculate neighbour coordinates
            let nx = x as isize + dx as isize;
            let ny = y as isize + dy as isize;

            // 2. Check if neighbour is outside the box
            if nx < 0 || nx >= HEIGHT as isize || ny < 0 || ny >= WIDTH as isize {
                continue;
            }

            // 3. Calculate amount of bombs
            if bomb_raster[nx as usize][ny as usize] == MINES {
                count += 1;
            }

            let total_mines = count_to_char(count);
            bomb_raster[x][y] = total_mines;
        }
    }
    bomb_raster.to_vec()
}

fn count_to_char(count: i32) -> char {
    match count {
        1 => ONE,
        2 => TWO,
        3 => THREE,
        4 => FOUR,
        5 => FIVE,
        6 => SIX,
        7 => SEVEN,
        8 => EIGHT,
        _ => '0',
    }
}

fn main() {
    let mut raster = vec![vec![SAFE; WIDTH]; HEIGHT];
    let mut bomb_raster = vec![vec![SAFE; WIDTH]; HEIGHT];
    let mut set_mines: Vec<Vec<usize>> = Vec::new();

    // Get random mines
    for _i in 0..NUM_MINES {
        let mine_row: usize = rand::rng().random_range(0..(HEIGHT));
        let mine_column: usize = rand::rng().random_range(0..(WIDTH));

        set_mines.push(vec![mine_row, mine_column]);
    }

    // Place mines in raster
    for mine in set_mines.iter() {
        let x = mine[0];
        let y = mine[1];
        bomb_raster[x][y] = MINES;
    }

    print!("                ");
    for i in 0..WIDTH {
        print!(" {i}   ");
    }
    println!();
    for (rowid, row) in bomb_raster.iter().enumerate() {
        // Print all the rows
        println!("rowid: {rowid}, row: {:?}", row);
    }

    loop {
        let mut count: i32 = 0;
        let mut x: usize = 0;
        let mut y: usize = 0;

        // Add a top column row with the numbers 0-9, maar wel boven de jusite plek
        print!("                ");
        for i in 0..WIDTH {
            print!(" {i}   ");
        }
        println!();
        for (rowid, row) in raster.iter().enumerate() {
            // Print all the rows
            println!("rowid: {rowid}, row: {:?}", row);
        }

        // Get user input
        println!("Geef coördinaat (x y):");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let parts: Vec<usize> = input
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        if parts.len() == 2 {
            x = parts[0];
            y = parts[1];
            if x >= HEIGHT || y >= WIDTH {
                println!(
                    "Coördinaten buiten het bord! Kies x tussen 0-{} en y tussen 0-{}.",
                    HEIGHT - 1,
                    WIDTH - 1
                );
                continue;
            }
        } else {
            println!("Ongeldige invoer! Gebruik bijvoorbeeld: 4 2");
            continue;
        }

        if bomb_raster[x][y] == MINES {
            println!("Game Over! Je bent op een mijn gestapt!");
            break;
        }

        println!(
            "chosen x: {x}, chosen y: {y}, chosen char: {:?}",
            raster[x][y]
        );
        make_bomb_raster(&mut bomb_raster, x, y);
        raster[x][y] = bomb_raster[x][y];
    }
}
