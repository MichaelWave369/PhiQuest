use phiquest::Game;
use std::io::{self, BufRead, Write};

fn main() -> io::Result<()> {
    let mut game = Game::default();
    println!("PHIQUEST / THE JANITOR PROTOCOL\n{}\nType help for commands.", game.look());
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();
    loop {
        print!("> ");
        io::stdout().flush()?;
        let Some(line) = lines.next() else { break };
        let line = line?;
        if line.trim().eq_ignore_ascii_case("quit") { break; }
        println!("{}", game.act(&line));
    }
    Ok(())
}
