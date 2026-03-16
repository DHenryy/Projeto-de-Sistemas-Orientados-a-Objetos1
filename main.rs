use std::io::{self, Write};

#[derive(Debug)]
enum Lampada {
    Ligada,
    Desligada,
}

fn lampada () {
    let mut estado = Lampada::Desligada;

    loop {
        println!("A lâmpada está atualmente: {:?}", estado);
        println!("Digite 'ligar' para ligar a lâmpada, 'desligar' para desligá-la ou 'sair' para encerrar o programa.");

        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Falha ao ler a entrada");
        let input = input.trim().to_lowercase();

        match input.as_str() {
            "ligar" => {
                estado = Lampada::Ligada;
                println!("A lâmpada foi ligada.");
            }
            "desligar" => {
                estado = Lampada::Desligada;
                println!("A lâmpada foi desligada.");
            }
            "sair" => {
                println!("Encerrando o programa.");
                break;
            }
            _ => {
                println!("Comando inválido. Por favor, tente novamente.");
            }
        }
    }
}
fn main () {
    lampada();
}