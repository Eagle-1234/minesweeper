use rand::prelude::*;
use std::io;

const WIDTH: usize = 10;
const HEIGHT: usize = 10;
const NUM_MINES: usize = 10;

const MINES: char = '#';
const SAFE: char = '.';
const GUESED: char = 'S';

fn flood_fill(raster: &mut Vec<Vec<char>>, bomb_raster: &Vec<Vec<char>>, x: usize, y: usize) {
    if raster[x][y] != SAFE {
        return;
    }

    if bomb_raster[x][y] != SAFE {
        raster[x][y] = bomb_raster[x][y];
        return;
    }

    raster[x][y] = GUESED;

    for dx in -1..=1_isize {
        for dy in -1..=1_isize {
            if dx == 0 && dy == 0 {
                continue;
            }

            let nx = dx + x as isize;
            let ny = dy + y as isize;

            if nx < 0 || nx >= HEIGHT as isize || ny < 0 || ny >= WIDTH as isize {
                continue;
            }

            flood_fill(raster, bomb_raster, nx as usize, ny as usize);
        }
    }
}

fn make_bomb_raster(bomb_raster: &mut Vec<Vec<char>>, set_mines: &[(usize, usize)]) {
    for &(x, y) in set_mines {
        for dx in -1..=1_isize {
            for dy in -1..=1_isize {
                if dx == 0 && dy == 0 {
                    continue;
                }

                let nx = x as isize + dx;
                let ny = y as isize + dy;

                if nx < 0 || nx >= HEIGHT as isize || ny < 0 || ny >= WIDTH as isize {
                    continue;
                }

                let nx = nx as usize;
                let ny = ny as usize;

                if bomb_raster[nx][ny] != MINES {
                    bomb_raster[nx][ny] = if bomb_raster[nx][ny] == SAFE {
                        '1'
                    } else {
                        ((bomb_raster[nx][ny] as u8) + 1) as char
                    };
                }
            }
        }
    }
}

fn print_board(raster: &Vec<Vec<char>>) {
    // Bovenste kolomnummers
    print!("    ");
    for col in 0..WIDTH {
        print!(" {} ", col);
    }
    println!();

    // Bovenrand
    print!("   ┌");
    for _ in 0..WIDTH {
        print!("───");
    }
    println!("┐");

    // Rijen met inhoud en ANSI-kleuren
    for (row_idx, row) in raster.iter().enumerate() {
        print!("{row_idx:>2} │");
        for &cell in row {
            let styled = match cell {
                '.' => "\x1b[90m · \x1b[0m".to_string(), // Dicht (grijs)
                'S' => "   ".to_string(),                 // Leeg geopend
                '#' => "\x1b[1;31m * \x1b[0m".to_string(), // Mijn (rood)
                'F' => "\x1b[1;33m F \x1b[0m".to_string(), // Vlag (geel)
                '1' => "\x1b[1;34m 1 \x1b[0m".to_string(), // Blauw
                '2' => "\x1b[1;32m 2 \x1b[0m".to_string(), // Groen
                '3' => "\x1b[1;31m 3 \x1b[0m".to_string(), // Rood
                '4' => "\x1b[1;35m 4 \x1b[0m".to_string(), // Paars
                '5' => "\x1b[1;33m 5 \x1b[0m".to_string(), // Geel
                '6' => "\x1b[1;36m 6 \x1b[0m".to_string(), // Cyaan
                '7' => "\x1b[1;37m 7 \x1b[0m".to_string(), // Wit
                '8' => "\x1b[1;90m 8 \x1b[0m".to_string(), // Donkergrijs
                _ => format!(" {cell} "),
            };
            print!("{styled}");
        }
        println!("│");
    }

    // Onderrand
    print!("   └");
    for _ in 0..WIDTH {
        print!("───");
    }
    println!("┘");
}

fn check_win(raster: &Vec<Vec<char>>, bomb_raster: &Vec<Vec<char>>) -> bool {
    for x in 0..HEIGHT {
        for y in 0..WIDTH {
            // Als er nog een veilig vakje dicht is (of gevlagd staat), heb je nog niet gewonnen
            if bomb_raster[x][y] != MINES && (raster[x][y] == SAFE || raster[x][y] == 'F') {
                return false;
            }
        }
    }
    true
}

fn main() {
    let mut raster = vec![vec![SAFE; WIDTH]; HEIGHT];
    let mut bomb_raster = vec![vec![SAFE; WIDTH]; HEIGHT];
    let mut set_mines: Vec<(usize, usize)> = Vec::new();
    let mut rng = rand::rng();

    // Unieke mijnen genereren
    while set_mines.len() < NUM_MINES {
        let mine_row: usize = rng.random_range(0..HEIGHT);
        let mine_column: usize = rng.random_range(0..WIDTH);

        if bomb_raster[mine_row][mine_column] != MINES {
            bomb_raster[mine_row][mine_column] = MINES;
            set_mines.push((mine_row, mine_column));
        }
    }

    make_bomb_raster(&mut bomb_raster, &set_mines);

    let mut message = String::new();

    loop {
        // Scherm leegmaken en bord tekenen
        print!("\x1b[2J\x1b[1;1H");
        println!("=== MINESWEEPER ({NUM_MINES} mijnen) ===");
        println!("Invoer: 'x y' om te openen, of 'f x y' om een vlag te plaatsen/verwijderen.\n");
        print_board(&raster);

        if !message.is_empty() {
            println!("\n> {message}");
            message.clear();
        }

        // Invoer opvragen
        println!("\nJouw zet:");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let tokens: Vec<&str> = input.split_whitespace().collect();

        // Check of de speler een vlag wil plaatsen/verwijderen ('f x y')
        if tokens.len() == 3 && tokens[0].eq_ignore_ascii_case("f") {
            if let (Ok(x), Ok(y)) = (tokens[1].parse::<usize>(), tokens[2].parse::<usize>()) {
                if x < HEIGHT && y < WIDTH {
                    if raster[x][y] == SAFE {
                        raster[x][y] = 'F';
                    } else if raster[x][y] == 'F' {
                        raster[x][y] = SAFE;
                    } else {
                        message = "Je kunt geen vlag op een geopend vakje plaatsen.".to_string();
                    }
                    continue;
                }
            }
            message = format!(
                "Ongeldige vlag-coördinaten! Kies x tussen 0-{} en y tussen 0-{}.",
                HEIGHT - 1,
                WIDTH - 1
            );
            continue;
        }

        // Normale zet ('x y')
        if tokens.len() == 2 {
            if let (Ok(x), Ok(y)) = (tokens[0].parse::<usize>(), tokens[1].parse::<usize>()) {
                if x >= HEIGHT || y >= WIDTH {
                    message = format!(
                        "Coördinaten buiten het bord! Kies x tussen 0-{} en y tussen 0-{}.",
                        HEIGHT - 1,
                        WIDTH - 1
                    );
                    continue;
                }

                if raster[x][y] == 'F' {
                    message = "Dit vakje heeft een vlag! Haal die eerst weg met 'f x y'.".to_string();
                    continue;
                }

                if bomb_raster[x][y] == MINES {
                    print!("\x1b[2J\x1b[1;1H");
                    println!("=== GAME OVER! Je bent op een mijn gestapt ({x}, {y}) ===\n");
                    print_board(&bomb_raster);
                    break;
                }

                flood_fill(&mut raster, &bomb_raster, x, y);

                if check_win(&raster, &bomb_raster) {
                    print!("\x1b[2J\x1b[1;1H");
                    println!("=== GEFELICITEERD! Je hebt alle veilige vakjes geopend! ===\n");
                    print_board(&bomb_raster);
                    break;
                }
                continue;
            }
        }

        message = "Ongeldige invoer! Gebruik bijvoorbeeld: '4 2' of 'f 4 2'".to_string();
    }
}