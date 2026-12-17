use std::{fmt::Display, fs::File, io::{self, BufRead, BufReader}, path::Path};





/// Searches for a given word in the path.
/// 
/// Opens the path given and loops through each line to find if it contains the search word.
/// If case_sensitive_search is set to true it will only find lines that match case and letter/s exactly.
/// If case_sensitive_search is set to false it will find all lines that match letter/s exactly
/// 
/// # Panics
/// Will panic on io read error.
/// Will also panic on reading line to buf
/// 
/// # Examples
/// 
/// search_for_give_word_in_file("foo.txt","cat",true);
/// 
/// search_for_give_word_in_file("bar.txt","cAT",false);
/// 



pub fn search_for_given_word_in_file<P:AsRef<Path >> (path:P,search_word:&str,case_sensitive_search:bool){


    let file = File::open(path).expect("Error opening file");
    let mut buf_reader = BufReader::new(file);
    let mut buf = String::new();
    let mut line_number = 1;
    let search_word_lower_case = search_word.to_lowercase();

    while buf_reader.read_line(&mut buf).expect("unexpected error trying to read line from buffer") > 0 {
        let line = buf.trim_end_matches(&['\r','\n']);
        let found;
        if case_sensitive_search{
        found = line.contains(search_word);
        }else{
            found = line.to_lowercase().contains(&search_word_lower_case);
        }


        if found {
            println!("\nLine: {:?}, Line number: {:?}",line,line_number);
        }

        buf.clear();
        line_number += 1;

    }
    



}
