// O rust não tem garbage collector
// O RUST usa uma abordagem chamada RAII (Resource Acquisition Is Initialization)
// que em portugues significa "Aquisição de um Recurso representa a sua Inicialização", ou seja,
// o RUST precisa de um escopo definido aonde as variáveis são definidas. Então não podemos declarar
// variáveis no escopo principal do programa, mas podemos declarar variáveis no escopo de uma função

// AO final do escopo, o compilador libera a memória usando o DROP. O DROP será chamado para cada uma
// das variáveis presentes no escopo para fazer a desalocação


// O RUST também é uma linguagem estaticamente tipada, ou seja, todas as vezes que uma variável é declarada,
// o compilador precisa saber qual é o tipo da variável. Obs.: Quando o tipo não definido o compilador
// faz a inferência, ou sejá, através da sintax ou do contexto o compilador tentará "adivinhar" qual
// é o tipo.

// Para que uma variável seja mutável, usamos a palavra-chave "mut"
// Exemplo.: let mut total = 30; total = 40;

// As constantes são declaradas com a palavra-chave "const" e podem ser criadas tanto no escopo
// global quanto no escopo de uma função. Obs: As constantes devem ser sempre em maiúsculas e declaradas
// obrigatoriamente com o tipo da variável


const SECONDS_IN_MINUTE: u32 = 60;
const MINUTES_IN_HOUR: u32 = 60;
const SECONDS_IN_HOUR: u32 = MINUTES_IN_HOUR * SECONDS_IN_MINUTE;

fn main() { // inicio do escopo

    let total = 30;
    let total_in_seconds = total * SECONDS_IN_HOUR;
    println!("Trabalhou {} horas", total);
    println!("Trabalhou {} segundos", total_in_seconds);

    {
        let total = total + 20;
        println!("No escopo interno, Trabalhou {} horas", total);
    }

} // fim do escopo


