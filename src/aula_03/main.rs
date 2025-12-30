// Os tipos primitivos em RUST são divididos em 2 grupos:
/* 1. Escalares
    - Representam um único valor contido numa escala conhecida.
    - Permitem a comparação direta entre valores.

    Tipos:
    - Inteiros  (integer) ex.: 25
    - Flutuante (floating point) ex.: 25.5
    - Booleanos (bool) ex.: true, false
    - Caracteres (char) ex.: 'a'

*/

/* # Escalares - Inteiros

| bits | signed | unsigned |
|------|--------|----------|
| 8    | i8     | u8       |
| 16   | i16    | u16      |
| 32   | i32    | u32      |
| 64   | i64    | u64      |
| 128  | i128   | u128     |
| arch | isize  | usize    |
                    │
            │       └── Suporta apenas números naturais  (0,1,2,3, ...)
            │
            └── Suporta números inteiros ( ... ,-3, -2, -1, 0, 1, 2, 3, ... )

## signed
range: -(2ⁿ⁻¹) até 2ⁿ⁻¹ − 1
i8: -128 até 127   [-(2⁷) até 2⁷ − 1]

## unsigned
range: 0 até 2ⁿ − 1
u8: 0 até 255   [0 até 2⁸ − 1]

*/

/* 2. Compostos
    Tuplas (tuple) ex.: (5, 25, true, 25.5, 'a')
    Matriz (array) ex.: [1, 2, 3, 4, 5]
*/

fn main() {
    // let x: u8 = 5; // ou let x = 5_u8;
    // let _y: u8 = x - 20;

    // Primitivos - Escalares - Integers
    // let x = 5;
    // let y = 199_456_898_9;
    // let h = 0xff; // hexadecimal
    // let o = 0o77; // octal
    // let b = 0b1111_0000; // binário
    // let by = b'A'; // byte
    //
    // // Primitivos - Escalares - Floats
    // let a = 25.1;
    // let b = 25.1_f64;
    // let c:f32 = 25.1; // Raramente usado, exceto se o programa tiver uma limitação de recurso
    //
    // // Primitivos - Escalares - Booleanos
    // let d = true;
    // let e = false;
    //
    // // Primitivos - Escalares - Caracteres
    // let f = 'a';
    // let g = 'A';
    // let h = '1';
    // let i = '🚀';

    // Primitivos - Compostos - Tuplas
    let numbers = (1, 2, 3);
    println!("Os itens da tupla são: {:?}", numbers);
    println!("O segundo item da tupla é: {}", numbers.1);

    // Primitivos - Compostos - Arrays
    let nums = [1, 2, 3];
    println!();
    println!("Os itens do array são: {:?}", nums);
    println!("O segundo item do array é: {}", nums[1]);
    // Slace
    println!("O Segundo e Terceiro item do array é: {:?}", &nums[1..3]);
    println!("Os Primeiro e o segundo item do array são: {:?}", &nums[..2]);

}