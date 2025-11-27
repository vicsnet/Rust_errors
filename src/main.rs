use std::{fs::File, io::ErrorKind};


// Recoverable Errors with Result

enum Result<T, E>{
    Ok(T),
    Err(E)
}

fn main() {
    let greeting_file_result = File::open("hello.txt");

    let greeting_file = match greeting_file_result{
        Ok(file)=>file,
        // Err(error)=>panic!("Problem opening the file: {error:?}"),
        Err(error)=>match error.kind(){
            ErrorKind::NotFound => match File::create("hello.txt"){
                Ok(fc) =>fc,
                Err(e) => panic!("problem creating the file: {e:?}"),
            },
            _ =>{
                panic!("problem opemimg the file: {error:?}")
            }
        }
    };
    
    // panic!("Crash and burn");

    // println!("Hello, world!");


}
