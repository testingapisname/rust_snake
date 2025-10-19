use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute, queue,
    style::{Color, Print, SetForegroundColor},
    terminal::{self, ClearType},
};
use rand::Rng;
use std::{
    collections::VecDeque,
    io::{stdout, Write},
    thread,
    time::{Duration, Instant},
};

#[derive(Copy, Clone, PartialEq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Copy, Clone, PartialEq)]
struct Position {
    x: u16,
    y: u16,
}

fn main() -> std::io::Result<()> {
    let (width, height) = (30, 20);
    let mut stdout = stdout();

    terminal::enable_raw_mode()?;
    execute!(stdout, terminal::EnterAlternateScreen, cursor::Hide)?;

    // Initialize snake
    let mut snake = VecDeque::from(vec![
        Position { x: 5, y: 5 },
        Position { x: 4, y: 5 },
        Position { x: 3, y: 5 },
    ]);
    let mut dir = Direction::Right;
    let mut next_dir = dir;
    let mut food = random_food(&snake, width, height);
    let mut last_update = Instant::now();
    let mut game_over = false;
    let mut game_over_reason = String::new();
    let mut running = true;

    // Main game loop
    while running && !game_over {
        // Read input (drain all events)
        while event::poll(Duration::from_millis(10))? {
            if let Event::Key(key_event) = event::read()? {
                match key_event.code {
                    KeyCode::Up if dir != Direction::Down => next_dir = Direction::Up,
                    KeyCode::Down if dir != Direction::Up => next_dir = Direction::Down,
                    KeyCode::Left if dir != Direction::Right => next_dir = Direction::Left,
                    KeyCode::Right if dir != Direction::Left => next_dir = Direction::Right,
                    KeyCode::Char('q') => running = false,
                    _ => {}
                }
            }
        }

        // Update game state periodically
        if last_update.elapsed() >= Duration::from_millis(150) {
            last_update = Instant::now();
            dir = next_dir;

            // Move snake
            let mut new_head = *snake.front().unwrap();
            match dir {
                Direction::Up => new_head.y -= 1,
                Direction::Down => new_head.y += 1,
                Direction::Left => new_head.x -= 1,
                Direction::Right => new_head.x += 1,
            }

            // Check collisions
            if new_head.x == 0 || new_head.x == width || new_head.y == 0 || new_head.y == height {
                game_over_reason = "You hit the wall!".to_string();
                game_over = true;
                continue;
            }
            if snake.contains(&new_head) {
                game_over_reason = "You ran into yourself!".to_string();
                game_over = true;
                continue;
            }

            snake.push_front(new_head);

            // Handle food or erase tail
            if new_head.x == food.x && new_head.y == food.y {
                food = random_food(&snake, width, height);
            } else {
                let tail = *snake.back().unwrap();
                queue!(
                    stdout,
                    cursor::MoveTo(tail.x, tail.y),
                    Print(" ")
                )?;
                snake.pop_back();
            }

            // Render frame
            // Draw top wall
            for x in 0..=width {
                queue!(
                    stdout,
                    cursor::MoveTo(x, 0),
                    SetForegroundColor(Color::Blue),
                    Print("█")
                )?;
            }

            // Draw bottom wall
            for x in 0..=width {
                queue!(
                    stdout,
                    cursor::MoveTo(x, height),
                    SetForegroundColor(Color::Blue),
                    Print("█")
                )?;
            }

            // Draw left and right walls
            for y in 0..=height {
                queue!(
                    stdout,
                    cursor::MoveTo(0, y),
                    SetForegroundColor(Color::Blue),
                    Print("█"),
                    cursor::MoveTo(width, y),
                    Print("█")
                )?;
            }

            // Draw snake
            for Position { x, y } in &snake {
                queue!(
                    stdout,
                    cursor::MoveTo(*x, *y),
                    SetForegroundColor(Color::Green),
                    Print("■")
                )?;
            }

            // Draw food
            queue!(
                stdout,
                cursor::MoveTo(food.x, food.y),
                SetForegroundColor(Color::Red),
                Print("●"),
                // Status bar
                cursor::MoveTo(0, height + 2),
                SetForegroundColor(Color::White),
                Print(format!("Press 'q' to quit.   Length: {}", snake.len()))
            )?;



            stdout.flush()?;
        }

        thread::yield_now();
    }

    // Exit screen
    execute!(
        stdout,
        terminal::LeaveAlternateScreen,
        cursor::Show,
        SetForegroundColor(Color::White)
    )?;
    terminal::disable_raw_mode()?;

    println!("Game over! {}", game_over_reason);
    println!("Final length: {}", snake.len());

    Ok(())
}

fn random_food(snake: &VecDeque<Position>, width: u16, height: u16) -> Position {
    let mut rng = rand::thread_rng();
    loop {
        let pos = Position {
            x: rng.gen_range(1..width),
            y: rng.gen_range(1..height),
        };
        if !snake.contains(&pos) {
            return pos;
        }
    }
}
