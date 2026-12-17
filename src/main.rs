
use wordFinder::{handle_file_or_dir};
use wordFinder::{search_word};
fn main() {
    let mut args = std::env::args();


    // Ensure correct amount of arguments
    if args.len() < 3{
        println!("here ::: {}",args.len());
        panic!("unexpected amount of arguments given: \n Usage: wordFinder {{ directory or file name }} {{ search word }} {{ Optional non-case sensitive to true }}");
    }
    // Read off the path of the executable
    args.next();


    // second argument should be passed as a file name or a directory name
    let file_name_or_directory = args.next().unwrap();
    let search_word = args.next().unwrap();
    let Ok(paths_read) = handle_file_or_dir::FilesInPath::new(file_name_or_directory) else{
        eprintln!("Error getting paths into a readable structure");
        panic!("Terminating program");
    };
    let case_sensitive_arg = args.next();


    let case_sensitive_search = match case_sensitive_arg{
        Some(_) => false,
        None => true,
    };


    for path in paths_read.paths{

        search_word::search_for_given_word_in_file(path, &search_word,case_sensitive_search);

    }


    


    


}
