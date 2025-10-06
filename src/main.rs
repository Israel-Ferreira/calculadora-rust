use std::io;


fn main() {
    println!("Hello, world!");


    println!("Qual operação, você deseja realizar: ");
    let mut operacao =  String::new();

    io::stdin().read_line(&mut operacao)
        .expect("Failed to read line");



    println!("Informe o primeiro número: ");
    let mut num1 = String::new();

    io::stdin().read_line(&mut num1)
        .expect("Failed to read line");

    let num1 : i32 = num1.trim().parse().expect("Please type a number!");



    println!("Informe o segundo número: ");
    let mut num2 = String::new();

    io::stdin().read_line(&mut num2)
        .expect("Failed to read line");

    let num2 : i32 = num2.trim().parse().expect("Please type a number!");




    let resultado_operacao = match operacao.trim() {
        "+" | "soma" => somar(num1,num2),
        "-" | "Subtração" => subtrair(num1,num2),
        "*" | "X" | "Multiplicação" => multiplicar(num1,num2),
        "/" | "Divisão" => divisao(num1,num2),
        _  => 0
    };


    println!("O Resultado é {resultado_operacao}");
}


fn somar(num1: i32, num2: i32) -> i32 {
    num1 + num2
}

fn subtrair(num1: i32, num2: i32) -> i32 {
    num1 - num2
}


fn multiplicar(a: i32, b: i32) -> i32 {
    a * b
}

fn divisao(num1: i32, num2: i32) -> i32 {
    num1 / num2
}