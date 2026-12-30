use rand::prelude::*;
use std::io;

const MINES: char = '#';
const SAFE: char = '.';
const GUESED: char = 'S';

fn read_usize(prompt: &str) -> usize {
    loop {
        println!("{prompt}");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        match input.trim().parse::<usize>() {
            Ok(num) => return num,
            Err(_) => println!("Ongeldige invoer! Vul een geldig getal in."),
        }
    }
}

fn read_dimensions() -> (usize, usize) {
    loop {
        println!("Hoe groot moet het bord zijn?");
        println!(
            "Voer 1 getal in voor vierkant (bijv. '10') of 2 getallen voor rechthoekig (bijv. '10 50'):"
        );

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let parts: Vec<usize> = input
            .split_whitespace()
            .filter_map(|s| s.parse().ok())
            .collect();

        match parts.as_slice() {
            [s] if *s >= 2 => return (*s, *s),
            [h, w] if *h >= 2 && *w >= 2 => return (*h, *w),
            _ => println!("Ongeldige invoer! Geef 1 of 2 getallen op die minimaal 2 zijn.\n"),
        }
    }
}

fn place_mines_safely(
    bomb_raster: &mut Vec<Vec<char>>,
    height: usize,
    width: usize,
    num_mines: usize,
    first_x: usize,
    first_y: usize,
) -> Vec<(usize, usize)> {
    let mut set_mines: Vec<(usize, usize)> = Vec::new();
    let mut rng = rand::rng();

    // Kijk of er genoeg plek is om ook de 8 buren rondom de eerste zet vrij te houden
    let mut safe_zone = 0;
    for dx in -1..=1_isize {
        for dy in -1..=1_isize {
            let nx = first_x as isize + dx;
            let ny = first_y as isize + dy;
            if nx >= 0 && nx < height as isize && ny >= 0 && ny < width as isize {
                safe_zone += 1;
            }
        }
    }
    let protect_neighbors = (height * width) - safe_zone >= num_mines;

    while set_mines.len() < num_mines {
        let mine_row: usize = rng.random_range(0..height);
        let mine_column: usize = rng.random_range(0..width);

        // Sla de eerste zet over (en de 8 buren als daar ruimte voor is)
        let dist_x = mine_row.abs_diff(first_x);
        let dist_y = mine_column.abs_diff(first_y);
        if protect_neighbors {
            if dist_x <= 1 && dist_y <= 1 {
                continue;
            }
        } else if mine_row == first_x && mine_column == first_y {
            continue;
        }

        if bomb_raster[mine_row][mine_column] != MINES {
            bomb_raster[mine_row][mine_column] = MINES;
            set_mines.push((mine_row, mine_column));
        }
    }

    set_mines
}

fn flood_fill(
    raster: &mut Vec<Vec<char>>,
    bomb_raster: &Vec<Vec<char>>,
    x: usize,
    y: usize,
    height: usize,
    width: usize,
) {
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

            if nx < 0 || nx >= height as isize || ny < 0 || ny >= width as isize {
                continue;
            }

            flood_fill(raster, bomb_raster, nx as usize, ny as usize, height, width);
        }
    }
}

fn make_bomb_raster(
    bomb_raster: &mut Vec<Vec<char>>,
    set_mines: &[(usize, usize)],
    height: usize,
    width: usize,
) {
    for &(x, y) in set_mines {
        for dx in -1..=1_isize {
            for dy in -1..=1_isize {
                if dx == 0 && dy == 0 {
                    continue;
                }

                let nx = x as isize + dx;
                let ny = y as isize + dy;

                if nx < 0 || nx >= height as isize || ny < 0 || ny >= width as isize {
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

fn print_board(raster: &Vec<Vec<char>>, width: usize) {
    // Bovenste kolomnummers
    print!("    ");
    for col in 0..width {
        print!("{col:>2} ");
    }
    println!();

    // Bovenrand
    print!("   ┌");
    for _ in 0..width {
        print!("───");
    }
    println!("┐");

    // Rijen met inhoud en ANSI-kleuren
    for (row_idx, row) in raster.iter().enumerate() {
        print!("{row_idx:>2} │");
        for &cell in row {
            let styled = match cell {
                '.' => "\x1b[90m · \x1b[0m".to_string(),   // Dicht (grijs)
                'S' => "\x1b[90m S \x1b[0m".to_string(),   // Geopend leeg (S)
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
    for _ in 0..width {
        print!("───");
    }
    println!("┘");
}

fn check_win(
    raster: &Vec<Vec<char>>,
    bomb_raster: &Vec<Vec<char>>,
    height: usize,
    width: usize,
) -> bool {
    for x in 0..height {
        for y in 0..width {
            if bomb_raster[x][y] != MINES && (raster[x][y] == SAFE || raster[x][y] == 'F') {
                return false;
            }
        }
    }
    true
}

fn main() {
    println!("=== MINESWEEPER INSTELLEN ===");

    // 1. Bordgrootte vragen (1 getal voor vierkant, 2 voor rechthoekig)
    let (height, width) = read_dimensions();

    // 2. Aantal mijnen vragen met limiet (minimaal 1, maximaal height*width - 1)
    let max_mines = (height * width) - 1;
    let num_mines = loop {
        let m = read_usize(&format!(
            "Hoeveel mijnen wil je plaatsen? (1 t/m {max_mines}):"
        ));
        if m >= 1 && m <= max_mines {
            break m;
        }
        println!("Kies een aantal mijnen tussen 1 en {max_mines}!");
    };

    let mut raster = vec![vec![SAFE; width]; height];
    let mut bomb_raster = vec![vec![SAFE; width]; height];
    let mut first_move = true;
    let mut message = String::new();

    loop {
        print!("\x1b[2J\x1b[1;1H");
        println!("=== MINESWEEPER ({height}x{width}, {num_mines} mijnen) ===");
        println!("Invoer: 'x y' om te openen, of 'f x y' om een vlag te plaatsen/verwijderen.\n");
        print_board(&raster, width);

        if !message.is_empty() {
            println!("\n> {message}");
            message.clear();
        }

        println!("\nJouw zet:");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read line");

        let tokens: Vec<&str> = input.split_whitespace().collect();

        // Vlag plaatsen/verwijderen ('f x y')
        if tokens.len() == 3 && tokens[0].eq_ignore_ascii_case("f") {
            if let (Ok(x), Ok(y)) = (tokens[1].parse::<usize>(), tokens[2].parse::<usize>()) {
                if x < height && y < width {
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
                height - 1,
                width - 1
            );
            continue;
        }

        // Normale zet ('x y')
        if tokens.len() == 2 {
            if let (Ok(x), Ok(y)) = (tokens[0].parse::<usize>(), tokens[1].parse::<usize>()) {
                if x >= height || y >= width {
                    message = format!(
                        "Coördinaten buiten het bord! Kies x tussen 0-{} en y tussen 0-{}.",
                        height - 1,
                        width - 1
                    );
                    continue;
                }

                if raster[x][y] == 'F' {
                    message =
                        "Dit vakje heeft een vlag! Haal die eerst weg met 'f x y'.".to_string();
                    continue;
                }

                // Plaats mijnen pas na de eerste open-zet zodat die altijd veilig is
                if first_move {
                    let set_mines =
                        place_mines_safely(&mut bomb_raster, height, width, num_mines, x, y);
                    make_bomb_raster(&mut bomb_raster, &set_mines, height, width);
                    first_move = false;
                }

                if bomb_raster[x][y] == MINES {
                    print!("\x1b[2J\x1b[1;1H");
                    println!("=== GAME OVER! Je bent op een mijn gestapt ({x}, {y}) ===\n");
                    print_board(&bomb_raster, width);
                    break;
                }

                flood_fill(&mut raster, &bomb_raster, x, y, height, width);

                if check_win(&raster, &bomb_raster, height, width) {
                    print!("\x1b[2J\x1b[1;1H");
                    println!("=== GEFELICITEERD! Je hebt alle veilige vakjes geopend! ===\n");
                    print_board(&bomb_raster, width);
                    break;
                }
                continue;
            }
        }

        message = "Ongeldige invoer! Gebruik bijvoorbeeld: '4 2' of 'f 4 2'".to_string();
    }
}
